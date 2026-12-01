use burn_backend::cast::ToElement;
use ndarray::ArrayBase;
use ort::environment::Environment;
use ort::session::Session;
use ort::ep::CUDA;
use ort::ep::ExecutionProvider;
use ort::ep::ExecutionProviderDispatch;
use ort::session::builder::AutoDevicePolicy;
use ort::session::builder::GraphOptimizationLevel;
use ort::sys::OrtHardwareDeviceType::OrtHardwareDeviceType_GPU;
use ort::value::TensorRef;
use ndarray::Array4;
use ort::value::ToShape;
use ort::value::Value;
use std::path::Path;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;
use std::sync::mpsc::TryRecvError;
use std::thread;
use std::thread::sleep;
use std::thread::yield_now;
use std::time::Instant;
use std::env as env2;
use crate::csa::move2csa;
use crate::env::get_env;
  
use crate::genmoves::gen_check;
use crate::mcts::MCTS;
use crate::node::Node;
use crate::sfen::to_board;
use crate::{bitboard::init, color::{BLACK, WHITE}, csa::csa2move, direction::ADIREC, sfen::to_sfen};
use crate::CommonMap;
//use burn::backend::Cuda;

use std::{clone, default, io::prelude::*, iter::Flatten, ops::Index, path::PathBuf, sync::{Arc, mpsc::TryRecvError::Empty}, vec};
use std::fs::File;
use std::str;
use std::io::Error;
use std::error;
use crate::atkop::is_attacked;
use crate::atkop::is_pinned_on_king;
use crate::attacks::Attacks;
use crate::board::Board;
use crate::color;
use crate::direction;
use crate::record;
use crate::class::make_output_label;
use burn_store::{ModuleSnapshot, SafetensorsStore};
use crate::common::SQUARENB;
use crate::common::PIECENB;
use crate::common::COLORNB;
use crate::feature::make_input_features;
use crate::feature::make_input_features2;
use crate::feature::make_input_features3;
use crate::feature::make_input_features4;
use crate::genmoves::gen_nocap;
use crate::genmoves::gen_cap;
use crate::genmoves::gen_drop;
use crate::genmoves::gen_evasion;
use crate::mate::MateSearchTree;
use crate::piece::KING;
use crate::piece::GOLD;
use crate::piece::EMPTY;
use crate::r#move::from;
use crate::r#move::to;
use crate::r#move::flag_promo;
use crate::r#move::piece_type;
use crate::r#move::cap_piece;
use crate::sfen;
use crate::test1::MyModule;
use crate::test1::is_move_valid;
use crate::tt::TT;
use rand::prelude::*;
use std::sync::mpsc;
use std::collections::BTreeMap;
use std::time::Duration;
use crate::hash;
use crate::piecetable::pt_init;

pub fn set_env() -> ort::Result<Environment> {
    let env = get_env()?;
    Ok(env)
}

pub struct Models {
    pub policy: Session,
    pub policy2: Session,
    pub value: Session,
}

impl Models{
    pub fn new() -> Self {
        let model_path = "./model/model.onnx";
        let model_path2 = "./model/model_value.onnx";
        //let flag = Path::new(model_path).exists();
        let env = set_env().unwrap();
        let sb = Session::builder(&env).unwrap();
        let sbb = Session::builder(&env).unwrap();
        let sbv = Session::builder(&env).unwrap();
        let p: AutoDevicePolicy = AutoDevicePolicy::PreferGPU;
        let mut sb2 = sb.with_auto_device(p).unwrap().with_optimization_level(GraphOptimizationLevel::Level3).unwrap();
        let mut sb3 = sbv.with_auto_device(p).unwrap().with_optimization_level(GraphOptimizationLevel::Level3).unwrap();
        let mut sb4 = sbb.with_auto_device(p).unwrap().with_optimization_level(GraphOptimizationLevel::Level3).unwrap();
        let mp = sb2.commit_from_file(model_path).unwrap();
        let mv = sb3.commit_from_file(model_path2).unwrap();
        let mp2 = sb4.commit_from_file(model_path).unwrap();
        Self {
            policy: mp,
            policy2: mp2,
            value: mv,
        }
    }
}

pub fn sigmoid(v: f32) ->f32{
    return 1.0 / (1.0 + f32::exp(-v));
}

pub fn analyze(am: &Attacks, cm: &CommonMap, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB], pctbl: &[BTreeMap<i8, Vec<i8>>; 2], num_tasks: u16)-> std::io::Result<()> {
    const DIM:usize = 4;
    const TEMPDIM:usize = 3;
    const DIM2:usize = 1;
    const ITERATION_LIMIT:i32 = 300;
    const BATCH_SIZE: i32 = 32;
    const LR:f64 = 0.003;
    const MSGTHRESHOLD:i16 = 20;
    const MATEDEPTHMAX:u16 = 9;

    let args: Vec<_> = env2::args().collect();
    /*if args.len() == 1 {
        println!("arg size = 1");
    }
    else {
        println!("arg size != 1");
    }*/
    //println!("{:?}", args);
    //return Ok(());
    let str_record_directory = "files/";
    let mut str_record_file_name = String::new();
    str_record_file_name.push_str(str_record_directory);
    str_record_file_name.push_str(&args[1].clone());
    let str_date = args[2].clone();
    let str_match = args[3].clone();
    let str_black_player = args[4].clone();
    let str_white_player = args[5].clone();
    let str_search_time_limit = args[6].clone();
    let temp_stl: u32 = str_search_time_limit.clone().parse().unwrap();// second
    let stl = temp_stl * 1000; // milli second

    //println!("England");
    let mut ms:Models = Models::new();
    //let mut ms2:Models = Models::new();

    println!("models init.");

    //let mut f = File::open("files/20220403_nhk_hai.txt")?;
    let mut f = File::open(str_record_file_name)?;
    let mut data = vec![];
    //let mut r: Record<'_> = record::Record::new();
    let mut buffer = String::new();
    let mut str_moves: Vec<&str> = vec![];
    let mut result: i16 = 0;
    let mut ply;
    let ret = f.read_to_string(&mut buffer);
    let mut lines = buffer.lines();
    while let Some(line) = lines.next() {
        let v: Vec<&str> = line.split(',').collect();
        let mut i: i16 = 0;
        for e in v {
            if e == "B" {
                result = crate::color::BLACK.try_into().unwrap();
                i += 2;
            }
            else if e == "W" {
                result = crate::color::WHITE.try_into().unwrap();
                i += 2;
            }
            else if e == "D" {
                result = 2;// The case of draw.
                i += 2;
            }
            else {
                if i == 2 {
                    i += 1
                } else {
                    str_moves.push(e);
                    i += 1;
                }       
            }
        }
        ply = i - 3;
        let r: crate::record::Record<'_> = crate::record::Record{str_moves: str_moves.clone(), result:result, ply: ply};
        data.push(r);
        str_moves.clear();
    }

    //vec_mst.push(mst);
    let rec = &data[0];
    //let limit = rec.ply;
    let ply_limit = rec.str_moves.len();
    //let limit = 3;
    let mut bt = sfen::to_board("lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1", &am, cm, ph);
    let mut acc = 0;
    let mut b_acc = 0;
    let mut w_acc = 0;
    let mut rank_within_three = 0;
    let mut vec_result:Vec<String> = vec![];
    let mut vec_result_first:Vec<String> = vec![];
    let mut vec_result_second:Vec<String> = vec![];
    let mut vec_result_third:Vec<String> = vec![];
    let mut vec_result_fourth:Vec<String> = vec![];
    let mut vec_result_mate:Vec<bool> = vec![];
    let mut vec_result_mate2:Vec<bool> = vec![];
    let mut vec_mate_pv:Vec<String> = vec![];
    let mut vec_mate_pv2:Vec<String> = vec![];
    /*let mut vec_rank_first:Vec<u16> = vec![];
    let mut vec_rank_second:Vec<u16> = vec![];
    let mut vec_rank_third:Vec<u16> = vec![];
    let mut vec_rank_fourth:Vec<u16> = vec![];*/
    let str_empty = String::new();
    for j in 0..ply_limit {
        vec_result_first.push(str_empty.clone());
        vec_result_second.push(str_empty.clone());
        vec_result_third.push(str_empty.clone());
        vec_result_fourth.push(str_empty.clone());
        vec_result_mate.push(false);
        vec_result_mate2.push(false);
        vec_mate_pv.push(str_empty.clone());
        vec_mate_pv2.push(str_empty.clone());
    }
    let mut vec_rank:Vec<u16> = vec![];
    for z in 0.. ply_limit {
        let s = rec.str_moves[z as usize];
        let m:u32 = csa2move(&bt, s, cm);
        let c = bt.color as usize;
        let str_sfen = to_sfen(&bt, cm);
        let mut str_sfen_vec:Vec<String> = vec!{};


        /*if z != ply_limit - 1 {
            bt.do_move(m, am, ph);
            continue;
        }*/

        // ここは後で削る
        str_sfen_vec.push(str_sfen.clone());
        str_sfen_vec.push(str_sfen.clone());
        let str_refs: Vec<&str> = str_sfen_vec.iter()
            .map(|s| s.as_str()) // String → &str
            .collect();
        let mut x0 = make_input_features2(str_refs, &am, cm, ph);
        let x: Vec<f32> = x0
        .iter()
        .flatten()
        .flatten()
        .copied()
        .collect();
        let input = ndarray::Array4::<f32>::from_shape_vec([2,105,9,9], x).unwrap();
        let mut input2 = TensorRef::from_array_view(&input).unwrap();
        let mut input2_2 = TensorRef::from_array_view(&input).unwrap();
        let  y = ms.policy.run(ort::inputs![input2.clone()]).unwrap();
        let y2 = &y[0].try_extract_tensor::<f32>().unwrap();
        let y3 = y2.clone().1;

        //break;
        /*let z = ms.value.run(ort::inputs![input2.clone()]).unwrap();
        let y4 = y2.clone().0;
        let y5 = &y[0];*/
        //break;
        //println!("{}", y3.len());
        //println!!("{}", y2.0);
        //println!("{}", y3[0]);
        //let oc: usize = c ^ 1;
        let local_ply = z + 1;
        println!("ply={}", local_ply);
        //println!("{}", s);
        let mut tt0 = TT::new();
        let mut tt1: TT = TT::new();
        let mut tt2: TT = TT::new();
        let mut tt3: TT = TT::new();
        let mut tt4: TT = TT::new();
        let mut tt5: TT = TT::new();
        let mut tt6: TT = TT::new();
        let mut tt7: TT = TT::new();
        let mut tt8: TT = TT::new();
        let mut tt9: TT = TT::new();
        let mut tt10: TT = TT::new();
        let mut tt11: TT = TT::new();
        let mut tt12: TT = TT::new();
        let mut tt13: TT = TT::new();
        // ToDo: is_abort用のchannelを追加する。
        let (th0_s0, th0_r0) = std::sync::mpsc::channel();// PN用 childがsend, mainがreceive
        let (th0_s1, th0_r1) = std::sync::mpsc::channel();// PN用 mainがsend, childがreceive
        let (th0_s2, th0_r2) = std::sync::mpsc::channel();// VN用 childがsend, mainがreceive
        let (th0_s3, th0_r3) = std::sync::mpsc::channel();// VN用 mainがsend, childがreceive
        let (th0_sr, th0_rr) = std::sync::mpsc::channel();// 結果取得用 childがsend, mainがreceive
        let (th0_sa, th0_ra) = std::sync::mpsc::channel();// abort用 mainがsend, childがreceive
        let (th1_s0, th1_r0) = std::sync::mpsc::channel();// PN用 childがsend, mainがreceive
        let (th1_s1, th1_r1) = std::sync::mpsc::channel();// PN用 mainがsend, childがreceive
        let (th1_s2, th1_r2) = std::sync::mpsc::channel();// VN用 childがsend, mainがreceive
        let (th1_s3, th1_r3) = std::sync::mpsc::channel();// VN用 mainがsend, childがreceive
        let (th1_sr, th1_rr) = std::sync::mpsc::channel();// 結果取得用 childがsend, mainがreceive
        let (th1_sa, th1_ra) = std::sync::mpsc::channel();// abort用 mainがsend, childがreceive
        let (th2_s0, th2_r0) = std::sync::mpsc::channel();// PN用 childがsend, mainがreceive
        let (th2_s1, th2_r1) = std::sync::mpsc::channel();// PN用 mainがsend, childがreceive
        let (th2_s2, th2_r2) = std::sync::mpsc::channel();// VN用 childがsend, mainがreceive
        let (th2_s3, th2_r3) = std::sync::mpsc::channel();// VN用 mainがsend, childがreceive
        let (th2_sr, th2_rr) = std::sync::mpsc::channel();// 結果取得用 childがsend, mainがreceive
        let (th2_sa, th2_ra) = std::sync::mpsc::channel();// abort用 mainがsend, childがreceive
        let (th3_s0, th3_r0) = std::sync::mpsc::channel();// PN用 childがsend, mainがreceive
        let (th3_s1, th3_r1) = std::sync::mpsc::channel();// PN用 mainがsend, childがreceive
        let (th3_s2, th3_r2) = std::sync::mpsc::channel();// VN用 childがsend, mainがreceive
        let (th3_s3, th3_r3) = std::sync::mpsc::channel();// VN用 mainがsend, childがreceive
        let (th3_sr, th3_rr) = std::sync::mpsc::channel();// 結果取得用 childがsend, 
        let (th3_sa, th3_ra) = std::sync::mpsc::channel();// abort用 mainがsend, childがreceive
        let (th4_s0, th4_r0) = std::sync::mpsc::channel();// PN用 childがsend, mainがreceive
        let (th4_s1, th4_r1) = std::sync::mpsc::channel();// PN用 mainがsend, childがreceive
        let (th4_s2, th4_r2) = std::sync::mpsc::channel();// VN用 childがsend, mainがreceive
        let (th4_s3, th4_r3) = std::sync::mpsc::channel();// VN用 mainがsend, childがreceive
        let (th4_sr, th4_rr) = std::sync::mpsc::channel();// 結果取得用 childがsend, mainがreceive
        let (th4_sa, th4_ra) = std::sync::mpsc::channel();// abort用 mainがsend, childがreceive
        let (th5_s0, th5_r0) = std::sync::mpsc::channel();// PN用 childがsend, mainがreceive
        let (th5_s1, th5_r1) = std::sync::mpsc::channel();// PN用 mainがsend, childがreceive
        let (th5_s2, th5_r2) = std::sync::mpsc::channel();// VN用 childがsend, mainがreceive
        let (th5_s3, th5_r3) = std::sync::mpsc::channel();// VN用 mainがsend, childがreceive
        let (th5_sr, th5_rr) = std::sync::mpsc::channel();// 結果取得用 childがsend, 
        let (th5_sa, th5_ra) = std::sync::mpsc::channel();// abort用 mainがsend, childがreceive
        let (th6_s0, th6_r0) = std::sync::mpsc::channel();// PN用 childがsend, mainがreceive
        let (th6_s1, th6_r1) = std::sync::mpsc::channel();// PN用 mainがsend, childがreceive
        let (th6_s2, th6_r2) = std::sync::mpsc::channel();// VN用 childがsend, mainがreceive
        let (th6_s3, th6_r3) = std::sync::mpsc::channel();// VN用 mainがsend, childがreceive
        let (th6_sr, th6_rr) = std::sync::mpsc::channel();// 結果取得用 childがsend, mainがreceive
        let (th6_sa, th6_ra) = std::sync::mpsc::channel();// abort用 mainがsend, childがreceive
        let (th7_s0, th7_r0) = std::sync::mpsc::channel();// PN用 childがsend, mainがreceive
        let (th7_s1, th7_r1) = std::sync::mpsc::channel();// PN用 mainがsend, childがreceive
        let (th7_s2, th7_r2) = std::sync::mpsc::channel();// VN用 childがsend, mainがreceive
        let (th7_s3, th7_r3) = std::sync::mpsc::channel();// VN用 mainがsend, childがreceive
        let (th7_sr, th7_rr) = std::sync::mpsc::channel();// 結果取得用 childがsend, 
        let (th7_sa, th7_ra) = std::sync::mpsc::channel();// abort用 mainがsend, childがreceive
        let (th8_s0, th8_r0) = std::sync::mpsc::channel();// PN用 childがsend, mainがreceive
        let (th8_s1, th8_r1) = std::sync::mpsc::channel();// PN用 mainがsend, childがreceive
        let (th8_s2, th8_r2) = std::sync::mpsc::channel();// VN用 childがsend, mainがreceive
        let (th8_s3, th8_r3) = std::sync::mpsc::channel();// VN用 mainがsend, childがreceive
        let (th8_sr, th8_rr) = std::sync::mpsc::channel();// 結果取得用 childがsend, mainがreceive
        let (th8_sa, th8_ra) = std::sync::mpsc::channel();// abort用 mainがsend, childがreceive
        let (th9_s0, th9_r0) = std::sync::mpsc::channel();// PN用 childがsend, mainがreceive
        let (th9_s1, th9_r1) = std::sync::mpsc::channel();// PN用 mainがsend, childがreceive
        let (th9_s2, th9_r2) = std::sync::mpsc::channel();// VN用 childがsend, mainがreceive
        let (th9_s3, th9_r3) = std::sync::mpsc::channel();// VN用 mainがsend, childがreceive
        let (th9_sr, th9_rr) = std::sync::mpsc::channel();// 結果取得用 childがsend, mainがreceive
        let (th9_sa, th9_ra) = std::sync::mpsc::channel();// abort用 mainがsend, childがreceive
        let (th10_s0, th10_r0) = std::sync::mpsc::channel();// PN用 childがsend, mainがreceive
        let (th10_s1, th10_r1) = std::sync::mpsc::channel();// PN用 mainがsend, childがreceive
        let (th10_s2, th10_r2) = std::sync::mpsc::channel();// VN用 childがsend, mainがreceive
        let (th10_s3, th10_r3) = std::sync::mpsc::channel();// VN用 mainがsend, childがreceive
        let (th10_sr, th10_rr) = std::sync::mpsc::channel();// 結果取得用 childがsend, mainがreceive
        let (th10_sa, th10_ra) = std::sync::mpsc::channel();// abort用 mainがsend, childがreceive
        let (th11_s0, th11_r0) = std::sync::mpsc::channel();// PN用 childがsend, mainがreceive
        let (th11_s1, th11_r1) = std::sync::mpsc::channel();// PN用 mainがsend, childがreceive
        let (th11_s2, th11_r2) = std::sync::mpsc::channel();// VN用 childがsend, mainがreceive
        let (th11_s3, th11_r3) = std::sync::mpsc::channel();// VN用 mainがsend, childがreceive
        let (th11_sr, th11_rr) = std::sync::mpsc::channel();// 結果取得用 childがsend, 
        let (th11_sa, th11_ra) = std::sync::mpsc::channel();// abort用 mainがsend, childがreceive
        let (th12_s0, th12_r0) = std::sync::mpsc::channel();// PN用 childがsend, mainがreceive
        let (th12_s1, th12_r1) = std::sync::mpsc::channel();// PN用 mainがsend, childがreceive
        let (th12_s2, th12_r2) = std::sync::mpsc::channel();// VN用 childがsend, mainがreceive
        let (th12_s3, th12_r3) = std::sync::mpsc::channel();// VN用 mainがsend, childがreceive
        let (th12_sr, th12_rr) = std::sync::mpsc::channel();// 結果取得用 childがsend, mainがreceive
        let (th12_sa, th12_ra) = std::sync::mpsc::channel();// abort用 mainがsend, childがreceive
        let (th13_s0, th13_r0) = std::sync::mpsc::channel();// PN用 childがsend, mainがreceive
        let (th13_s1, th13_r1) = std::sync::mpsc::channel();// PN用 mainがsend, childがreceive
        let (th13_s2, th13_r2) = std::sync::mpsc::channel();// VN用 childがsend, mainがreceive
        let (th13_s3, th13_r3) = std::sync::mpsc::channel();// VN用 mainがsend, childがreceive
        let (th13_sr, th13_rr) = std::sync::mpsc::channel();// 結果取得用 childがsend, mainがreceive
        let (th13_sa, th13_ra) = std::sync::mpsc::channel();// abort用 mainがsend, childがreceive
        let (thm0_s0, thm0_r0) = std::sync::mpsc::channel();//詰み探索タスク用 childがsend, mainがreceive
        let (thm1_s0, thm1_r0) = std::sync::mpsc::channel();//詰み探索タスク用 childがsend, mainがreceive
        // childに渡すのはs0, r1, s2, r3
        // mainが使うのはs1, r0, s3, r2
        //let ts0 = Sender::clone(&th0_s0);
        //let ts1 = Sender::clone(&th0_s1);
        let mut mst = MCTS::new("lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1", &am, cm, ph, th0_r1, th0_s0, th0_r3, th0_s2, th0_sr, th0_ra, tt0);
        mst.bt = to_board(&str_sfen, am, cm, ph);
        mst.search_time_limit = stl;
        let mut mst2: MCTS = MCTS::new("lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1", &am, cm, ph, th1_r1, th1_s0, th1_r3, th1_s2, th1_sr, th1_ra, tt1);
        mst2.bt = to_board(&str_sfen, am, cm, ph);
        mst2.search_time_limit = stl;
        let mut mst3: MCTS = MCTS::new("lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1", &am, cm, ph, th2_r1, th2_s0, th2_r3, th2_s2, th2_sr, th2_ra, tt2);
        mst3.bt = to_board(&str_sfen, am, cm, ph);
        mst3.search_time_limit = stl;
        let mut mst4: MCTS = MCTS::new("lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1", &am, cm, ph, th3_r1, th3_s0, th3_r3, th3_s2, th3_sr, th3_ra, tt3);
        mst4.bt = to_board(&str_sfen, am, cm, ph);
        mst4.search_time_limit = stl;
        let mut mst5: MCTS = MCTS::new("lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1", &am, cm, ph, th4_r1, th4_s0, th4_r3, th4_s2, th4_sr, th4_ra, tt4);
        mst5.bt = to_board(&str_sfen, am, cm, ph);
        mst5.search_time_limit = stl;
        let mut mst6: MCTS = MCTS::new("lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1", &am, cm, ph, th5_r1, th5_s0, th5_r3, th5_s2, th5_sr, th5_ra, tt5);
        mst6.bt = to_board(&str_sfen, am, cm, ph);
        mst6.search_time_limit = stl;
        let mut mst7: MCTS = MCTS::new("lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1", &am, cm, ph, th6_r1, th6_s0, th6_r3, th6_s2, th6_sr, th6_ra, tt6);
        mst7.bt = to_board(&str_sfen, am, cm, ph);
        mst7.search_time_limit = stl;
        let mut mst8: MCTS = MCTS::new("lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1", &am, cm, ph, th7_r1, th7_s0, th7_r3, th7_s2, th7_sr, th7_ra, tt7);
        mst8.bt = to_board(&str_sfen, am, cm, ph);
        mst8.search_time_limit = stl;
        let mut mst9: MCTS = MCTS::new("lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1", &am, cm, ph, th8_r1, th8_s0, th8_r3, th8_s2, th8_sr, th8_ra, tt8);
        mst9.bt = to_board(&str_sfen, am, cm, ph);
        mst9.search_time_limit = stl;
        let mut mst10: MCTS = MCTS::new("lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1", &am, cm, ph, th9_r1, th9_s0, th9_r3, th9_s2, th9_sr, th9_ra, tt9);
        mst10.bt = to_board(&str_sfen, am, cm, ph);
        mst10.search_time_limit = stl;
        let mut mst11: MCTS = MCTS::new("lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1", &am, cm, ph, th10_r1, th10_s0, th10_r3, th10_s2, th10_sr, th10_ra, tt10);
        mst11.bt = to_board(&str_sfen, am, cm, ph);
        mst11.search_time_limit = stl;
        let mut mst12: MCTS = MCTS::new("lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1", &am, cm, ph, th11_r1, th11_s0, th11_r3, th11_s2, th11_sr, th11_ra, tt11);
        mst12.bt = to_board(&str_sfen, am, cm, ph);
        mst12.search_time_limit = stl;
        let mut mst13: MCTS = MCTS::new("lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1", &am, cm, ph, th12_r1, th12_s0, th12_r3, th12_s2, th12_sr, th12_ra, tt12);
        mst13.bt = to_board(&str_sfen, am, cm, ph);
        mst13.search_time_limit = stl;
        let mut mst14: MCTS = MCTS::new("lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1", &am, cm, ph, th13_r1, th13_s0, th13_r3, th13_s2, th13_sr, th13_ra, tt13);
        mst14.bt = to_board(&str_sfen, am, cm, ph);
        mst14.search_time_limit = stl;
        let mut matet: MateSearchTree = MateSearchTree::new(str_sfen.clone(), am, cm, ph, stl, thm0_s0, 0);// 後で処理を追加する。
        let mut matet2: MateSearchTree = MateSearchTree::new(str_sfen.clone(), am, cm, ph, stl, thm1_s0, 1);

        /*for xxx in 0..81 {
            println!("{}", matet.bt.board[xxx]);
        }
        let atk = is_attacked(&bt, 57, 0, am);
        println!("{}", atk);
        let temp_cm = CommonMap::new();
        println!("bb_occupied[0]={}", matet.bt.bb_occupied[0]);
        println!("bb_occupied[1]={}", matet.bt.bb_occupied[1]);
        matet.mate_search_wrapper(5, am, ph, temp_cm);
        return Ok(());*/

        //println!("{}", &str_sfen);
        //let local_search_time_limit = 12000;
        let local_search_time_limit = stl;
        let local_time_buffer: u32 = 300;
        let mut local_sw = Instant::now();
        //mst.gen_root_moves(am, cm, ph);
        let mut moves:Vec<u32> = vec![];
        let mut temp_check_moves:Vec<u32> = vec![];
        let mut mate_search_flag = true;
        if is_attacked(&bt, bt.sq_king[c] as i8, c as i8, &am) == 0 {
            let no_capture_moves = gen_nocap(&bt, &am);
            let capture_moves = gen_cap(&bt, &am);
            let drop_moves = gen_drop(&mut bt, &am);
            for v in no_capture_moves {
                moves.push(v);
            }
            for v in capture_moves {
                moves.push(v);
            }
            for v in drop_moves {
                moves.push(v);
            }
            let temp_check_moves2 = gen_check(&mut bt, &am);
            for v in temp_check_moves2 {
                temp_check_moves.push(v);
            }
            if temp_check_moves.len() == 0 {
                mate_search_flag = false;
                //vec_result_mate.push(false);
            }
            println!("gen normal");
        }
        else
        {
            //println!("nwo sting");
            let evasion_moves = gen_evasion(&mut bt, &am, ph);
            for v in evasion_moves {
                moves.push(v);
            }
            println!("gen evasion");
        }
        /*if mate_search_flag {
            let mut idx: usize = 0;
            let mut tcm0: Vec<u32> = vec![];
            let mut tcm1: Vec<u32> = vec![];
            for check_move in temp_check_moves.clone() {
                if idx == 0 {
                    tcm0.push(check_move);
                }
                else {
                    tcm1.push(check_move);
                }
                idx ^= 1;
            }
            for check_move in tcm0.clone() {
                println!("task0 {}", move2csa(check_move));
                matet.root_check_moves.push(check_move);
            }
            for check_move in tcm1.clone() {
                println!("task1 {}", move2csa(check_move));
                matet2.root_check_moves.push(check_move);
            }
        }*/
        /*let t_temp_cm: CommonMap = CommonMap::new();
        let aaaaaaaaa = matet.root_check_moves.len();
        println!("{}", aaaaaaaaa);
        matet.mate_search_wrapper(9, am, ph, t_temp_cm);*/

        let mut legal_moves:Vec<u32> = vec![];
        let mut labels:Vec<u16> = vec![];
        let mut policy_values:Vec<f32> = vec![];
        let mut temp_policy_values:Vec<f32> = vec![];
        //let mut is_legal:Vec<bool> = vec![];
        let record_cl = make_output_label(m);
        //let record_pv = sigmoid(y3[record_cl as usize]);
        let record_pv = y3[record_cl as usize];
        let mut record_rank = 1;
        let mut max_value:f32 = record_pv;
        let mut max_index = 0;
        let mut index = 0;
        let mut record_index = index;
        let mut denomi: f32 = 0.0;
        for v in moves.clone() {
            if is_move_valid(&mut bt, v, &am, cm, ph) {
                legal_moves.push(v);
                let cl = make_output_label(v);
                labels.push(cl);
                //let pv = sigmoid(y3[cl as usize]);
                let pv = y3[cl as usize];
                policy_values.push(pv);
                temp_policy_values.push(pv);
                //.push(true);
                if pv > record_pv {
                    record_rank += 1;
                }
                if pv > max_value {
                    max_value = pv;
                    max_index = index;
                }
                if v == m {
                    record_index = index;
                }
                index += 1;
            }
            //else {
                //is_legal.push(false);
            //}
            //index += 1;
        }
        //println!("record_rank={}", record_rank);

        /*if record_rank == 1 {
            acc += 1;
        }*/
        /*if j == 118 {
            for v in legal_moves.clone() {
                println!("{}", move2csa(v));
            }
        }*/

        if max_index == 0 && record_index != 0 {
            max_index = record_index;
        }

        denomi = max_value;

        //println!("max_index={}", max_index);
        //println!("record_index={}", record_index);

        let mut second_value:f32 = f32::MIN;
        let mut second_index = 0;
        index = 0;

        if legal_moves.len() > 1 {
            temp_policy_values[max_index as usize] = f32::MIN;
            for v in legal_moves.clone() {
                let pv = temp_policy_values[index];
                if pv > second_value {
                    second_value = pv;
                    second_index = index;
                }
                index += 1;
            }
            denomi += second_value;
        }

        let mut third_value:f32 = f32::MIN;
        let mut third_index = 0;
        index = 0;

        if legal_moves.len() > 2 {
            temp_policy_values[second_index as usize] = f32::MIN;
            for v in legal_moves.clone() {
                let pv = temp_policy_values[index];
                if pv > third_value {
                    third_value = pv;
                    third_index = index;
                }
                index += 1;
            }
            denomi += third_value
        }

        let mut fourth_value:f32 = f32::MIN;
        let mut fourth_index = 0;
        index = 0;

        if legal_moves.len() > 3 {
            temp_policy_values[third_index as usize] = f32::MIN;
            for v in legal_moves.clone() {
                let pv = temp_policy_values[index];
                if pv > fourth_value {
                    fourth_value = pv;
                    fourth_index = index;
                }
                index += 1;
            }
            denomi += fourth_value;
        }

        /*let denomi = policy_values[max_index] + policy_values[second_index] + policy_values[third_index] + policy_values[fourth_index];
        println!("{}", (policy_values[max_index] / denomi));
        println!("{}", (policy_values[second_index] / denomi));
        println!("{}", (policy_values[third_index] / denomi));
        println!("{}", (policy_values[fourth_index] / denomi));*/

        //let denomi = policy_values[max_index] + policy_values[second_index] + policy_values[third_index] + policy_values[fourth_index];
        //break;

        let first_move = legal_moves[max_index];
        //bt.root_moves.push(first_move);
        mst.bt.root_moves.push(first_move);
        mst.root_output.push(policy_values[max_index] / denomi);
        mst2.bt.root_moves.push(first_move);
        mst2.root_output.push(policy_values[max_index] / denomi);
        mst3.bt.root_moves.push(first_move);
        mst3.root_output.push(policy_values[max_index] / denomi);
        mst4.bt.root_moves.push(first_move);
        mst4.root_output.push(policy_values[max_index] / denomi);
        mst5.bt.root_moves.push(first_move);
        mst5.root_output.push(policy_values[max_index] / denomi);
        mst6.bt.root_moves.push(first_move);
        mst6.root_output.push(policy_values[max_index] / denomi);
        mst7.bt.root_moves.push(first_move);
        mst7.root_output.push(policy_values[max_index] / denomi);
        mst8.bt.root_moves.push(first_move);
        mst8.root_output.push(policy_values[max_index] / denomi);
        mst9.bt.root_moves.push(first_move);
        mst9.root_output.push(policy_values[max_index] / denomi);
        mst10.bt.root_moves.push(first_move);
        mst10.root_output.push(policy_values[max_index] / denomi);
        mst11.bt.root_moves.push(first_move);
        mst11.root_output.push(policy_values[max_index] / denomi);
        mst12.bt.root_moves.push(first_move);
        mst12.root_output.push(policy_values[max_index] / denomi);
        mst13.bt.root_moves.push(first_move);
        mst13.root_output.push(policy_values[max_index] / denomi);
        mst14.bt.root_moves.push(first_move);
        mst14.root_output.push(policy_values[max_index] / denomi);
        //let record_move = legal_moves[record_index];
        //println!("{}", move2csa(first_move));
        //println!("{}", move2csa(record_move));
        if legal_moves.len() > 1 {
            let second_move = legal_moves[second_index];
            mst.root_output.push(policy_values[second_index] / denomi);
            //bt.root_moves.push(second_move);
            mst.bt.root_moves.push(second_move);
            mst2.root_output.push(policy_values[second_index] / denomi);
            mst2.bt.root_moves.push(second_move);
            mst3.root_output.push(policy_values[second_index] / denomi);
            mst3.bt.root_moves.push(second_move);
            mst4.root_output.push(policy_values[second_index] / denomi);
            mst4.bt.root_moves.push(second_move);
            mst5.root_output.push(policy_values[second_index] / denomi);
            mst5.bt.root_moves.push(second_move);
            mst6.root_output.push(policy_values[second_index] / denomi);
            mst6.bt.root_moves.push(second_move);
            mst7.bt.root_moves.push(first_move);
            mst7.root_output.push(policy_values[max_index] / denomi);
            mst8.bt.root_moves.push(first_move);
            mst8.root_output.push(policy_values[max_index] / denomi);
            mst9.bt.root_moves.push(first_move);
            mst9.root_output.push(policy_values[max_index] / denomi);
            mst10.bt.root_moves.push(first_move);
            mst10.root_output.push(policy_values[max_index] / denomi);
            mst11.bt.root_moves.push(first_move);
            mst11.root_output.push(policy_values[max_index] / denomi);
            mst12.bt.root_moves.push(first_move);
            mst12.root_output.push(policy_values[max_index] / denomi);
            mst13.bt.root_moves.push(first_move);
            mst13.root_output.push(policy_values[max_index] / denomi);
            mst14.bt.root_moves.push(first_move);
            mst14.root_output.push(policy_values[max_index] / denomi);
            //println!("{}", move2csa(second_move));
            if legal_moves.len() > 2 {
                let third_move = legal_moves[third_index];
                mst.root_output.push(policy_values[third_index] / denomi);
                mst.bt.root_moves.push(third_move);
                mst2.root_output.push(policy_values[third_index] / denomi);
                mst2.bt.root_moves.push(third_move);
                mst3.root_output.push(policy_values[third_index] / denomi);
                mst3.bt.root_moves.push(third_move);
                mst4.root_output.push(policy_values[third_index] / denomi);
                mst4.bt.root_moves.push(third_move);
                mst5.root_output.push(policy_values[third_index] / denomi);
                mst5.bt.root_moves.push(third_move);
                mst6.root_output.push(policy_values[third_index] / denomi);
                mst6.bt.root_moves.push(third_move);
                mst7.root_output.push(policy_values[third_index] / denomi);
                mst7.bt.root_moves.push(third_move);
                mst8.root_output.push(policy_values[third_index] / denomi);
                mst8.bt.root_moves.push(third_move);
                mst9.root_output.push(policy_values[third_index] / denomi);
                mst9.bt.root_moves.push(third_move);
                mst10.root_output.push(policy_values[third_index] / denomi);
                mst10.bt.root_moves.push(third_move);
                mst11.root_output.push(policy_values[third_index] / denomi);
                mst11.bt.root_moves.push(third_move);
                mst12.root_output.push(policy_values[third_index] / denomi);
                mst12.bt.root_moves.push(third_move);
                mst13.root_output.push(policy_values[third_index] / denomi);
                mst13.bt.root_moves.push(third_move);
                mst14.root_output.push(policy_values[third_index] / denomi);
                mst14.bt.root_moves.push(third_move);
                //bt.root_moves.push(third_move);
                //println!("{}", move2csa(third_move));
                if legal_moves.len() > 3 {
                    let fourth_move = legal_moves[fourth_index];
                    mst.root_output.push(policy_values[fourth_index] / denomi);
                    //bt.root_moves.push(fourth_move);
                    mst.bt.root_moves.push(fourth_move);
                    mst2.root_output.push(policy_values[fourth_index] / denomi);
                    mst2.bt.root_moves.push(fourth_move);
                    mst3.root_output.push(policy_values[fourth_index] / denomi);
                    mst3.bt.root_moves.push(fourth_move);
                    mst4.root_output.push(policy_values[fourth_index] / denomi);
                    mst4.bt.root_moves.push(fourth_move);
                    mst5.root_output.push(policy_values[fourth_index] / denomi);
                    mst5.bt.root_moves.push(fourth_move);
                    mst6.root_output.push(policy_values[fourth_index] / denomi);
                    mst6.bt.root_moves.push(fourth_move);
                    mst7.root_output.push(policy_values[fourth_index] / denomi);
                    mst7.bt.root_moves.push(fourth_move);
                    mst8.root_output.push(policy_values[fourth_index] / denomi);
                    mst8.bt.root_moves.push(fourth_move);
                    mst9.root_output.push(policy_values[fourth_index] / denomi);
                    mst9.bt.root_moves.push(fourth_move);
                    mst10.root_output.push(policy_values[fourth_index] / denomi);
                    mst10.bt.root_moves.push(fourth_move);
                    mst11.root_output.push(policy_values[fourth_index] / denomi);
                    mst11.bt.root_moves.push(fourth_move);
                    mst12.root_output.push(policy_values[fourth_index] / denomi);
                    mst12.bt.root_moves.push(fourth_move);
                    mst13.root_output.push(policy_values[fourth_index] / denomi);
                    mst13.bt.root_moves.push(fourth_move);
                    mst14.root_output.push(policy_values[fourth_index] / denomi);
                    mst14.bt.root_moves.push(fourth_move);
                    //println!("{}", move2csa(fourth_move));
                }
            }
        }

        //const STACK_SIZE: usize = 512*512*64;

        //const STACK_SIZE: usize = 512*512*1;
        /*std::thread::Builder::new()
            .stack_size(STACK_SIZE)
            .spawn(mst.root(am, cm, ph, pctbl))
            .unwrap()
            .join();*/

        //mst.root(am, cm, ph, pctbl);

        //let data = Arc::new(vec![1, 2, 3, 4, 5]);

        // childに渡すのはs0, r1, s2, r3
        // mainが使うのはs1, r0, s3, r2
        let handler_m0 = std::thread::spawn(move || {
            //if !mate_search_flag || matet.root_check_moves.len() == 0
            if !mate_search_flag {
                // yield_now()すべきか？
                let temp_s = String::new();
                let _ = matet.queue_to_main_thread.send(temp_s);
                yield_now();
                return;
            }
            println!("mate search start in task0");
            let temp_am:Attacks = gen_attack_table();
            let temp_cm: CommonMap = CommonMap::new();
            let temp_rndt: [[[u128; SQUARENB]; PIECENB]; COLORNB] = hash::ini_random_table();
            matet.mate_search_wrapper(MATEDEPTHMAX, &temp_am, &temp_rndt, temp_cm);
        });
        let handler_m1 = std::thread::spawn(move || {
            //if !mate_search_flag || matet2.root_check_moves.len() == 0
            if !mate_search_flag {
                // yield_now()すべきか？
                let temp_s = String::new();
                let _ = matet2.queue_to_main_thread.send(temp_s);
                yield_now();
                return;
            }
            println!("mate search start in task1");
            let temp_am:Attacks = gen_attack_table();
            let temp_cm: CommonMap = CommonMap::new();
            let temp_rndt: [[[u128; SQUARENB]; PIECENB]; COLORNB] = hash::ini_random_table();
            matet2.mate_search_wrapper(MATEDEPTHMAX, &temp_am, &temp_rndt, temp_cm);
        });
        let handler = std::thread::spawn(move|| {
            //let data = Arc::clone(&data);
            //mst.test100();
            //println!("nwo sting 0");
            let temp_am:Attacks = gen_attack_table();
            let temp_cm: CommonMap = CommonMap::new();
            let temp_rndt: [[[u128; SQUARENB]; PIECENB]; COLORNB] = hash::ini_random_table();
            let temp_pt = pt_init();
            mst.root(&temp_am, &temp_cm, &temp_rndt, &temp_pt);
            //mst.root(am, cm, ph, pctbl); //所有権を渡す
        });

        let handler2 = std::thread::spawn(move|| {
            //let data = Arc::clone(&data);
            //mst.test100();
            //println!("nwo sting 0");
            let temp_am:Attacks = gen_attack_table();
            let temp_cm: CommonMap = CommonMap::new();
            let temp_rndt: [[[u128; SQUARENB]; PIECENB]; COLORNB] = hash::ini_random_table();
            let temp_pt = pt_init();
            mst2.root(&temp_am, &temp_cm, &temp_rndt, &temp_pt);
            //mst.root(am, cm, ph, pctbl); //所有権を渡す
        });

        let handler3 = std::thread::spawn(move|| {
            //let data = Arc::clone(&data);
            //mst.test100();
            //println!("nwo sting 0");
            let temp_am:Attacks = gen_attack_table();
            let temp_cm: CommonMap = CommonMap::new();
            let temp_rndt: [[[u128; SQUARENB]; PIECENB]; COLORNB] = hash::ini_random_table();
            let temp_pt = pt_init();
            mst3.root(&temp_am, &temp_cm, &temp_rndt, &temp_pt);
            //mst.root(am, cm, ph, pctbl); //所有権を渡す
        });

        let handler4 = std::thread::spawn(move|| {
            //let data = Arc::clone(&data);
            //mst.test100();
            //println!("nwo sting 0");
            let temp_am:Attacks = gen_attack_table();
            let temp_cm: CommonMap = CommonMap::new();
            let temp_rndt: [[[u128; SQUARENB]; PIECENB]; COLORNB] = hash::ini_random_table();
            let temp_pt = pt_init();
            mst4.root(&temp_am, &temp_cm, &temp_rndt, &temp_pt);
            //mst.root(am, cm, ph, pctbl); //所有権を渡す
        });

        let handler5 = std::thread::spawn(move|| {
            //let data = Arc::clone(&data);
            //mst.test100();
            //println!("nwo sting 0");
            let temp_am:Attacks = gen_attack_table();
            let temp_cm: CommonMap = CommonMap::new();
            let temp_rndt: [[[u128; SQUARENB]; PIECENB]; COLORNB] = hash::ini_random_table();
            let temp_pt = pt_init();
            mst5.root(&temp_am, &temp_cm, &temp_rndt, &temp_pt);
            //mst.root(am, cm, ph, pctbl); //所有権を渡す
        });

        let handler6 = std::thread::spawn(move|| {
            //let data = Arc::clone(&data);
            //mst.test100();
            //println!("nwo sting 0");
            let temp_am:Attacks = gen_attack_table();
            let temp_cm: CommonMap = CommonMap::new();
            let temp_rndt: [[[u128; SQUARENB]; PIECENB]; COLORNB] = hash::ini_random_table();
            let temp_pt = pt_init();
            mst6.root(&temp_am, &temp_cm, &temp_rndt, &temp_pt);
            //mst.root(am, cm, ph, pctbl); //所有権を渡す
        });

        let handler7 = std::thread::spawn(move|| {
            //let data = Arc::clone(&data);
            //mst.test100();
            //println!("nwo sting 0");
            let temp_am:Attacks = gen_attack_table();
            let temp_cm: CommonMap = CommonMap::new();
            let temp_rndt: [[[u128; SQUARENB]; PIECENB]; COLORNB] = hash::ini_random_table();
            let temp_pt = pt_init();
            mst7.root(&temp_am, &temp_cm, &temp_rndt, &temp_pt);
            //mst.root(am, cm, ph, pctbl); //所有権を渡す
        });

        let handler8 = std::thread::spawn(move|| {
            //let data = Arc::clone(&data);
            //mst.test100();
            //println!("nwo sting 0");
            let temp_am:Attacks = gen_attack_table();
            let temp_cm: CommonMap = CommonMap::new();
            let temp_rndt: [[[u128; SQUARENB]; PIECENB]; COLORNB] = hash::ini_random_table();
            let temp_pt = pt_init();
            mst8.root(&temp_am, &temp_cm, &temp_rndt, &temp_pt);
            //mst.root(am, cm, ph, pctbl); //所有権を渡す
        });

        let handler9 = std::thread::spawn(move|| {
            //let data = Arc::clone(&data);
            //mst.test100();
            //println!("nwo sting 0");
            let temp_am:Attacks = gen_attack_table();
            let temp_cm: CommonMap = CommonMap::new();
            let temp_rndt: [[[u128; SQUARENB]; PIECENB]; COLORNB] = hash::ini_random_table();
            let temp_pt = pt_init();
            mst9.root(&temp_am, &temp_cm, &temp_rndt, &temp_pt);
            //mst.root(am, cm, ph, pctbl); //所有権を渡す
        });

        let handler10 = std::thread::spawn(move|| {
            //let data = Arc::clone(&data);
            //mst.test100();
            //println!("nwo sting 0");
            let temp_am:Attacks = gen_attack_table();
            let temp_cm: CommonMap = CommonMap::new();
            let temp_rndt: [[[u128; SQUARENB]; PIECENB]; COLORNB] = hash::ini_random_table();
            let temp_pt = pt_init();
            mst10.root(&temp_am, &temp_cm, &temp_rndt, &temp_pt);
            //mst.root(am, cm, ph, pctbl); //所有権を渡す
        });

        let handler11 = std::thread::spawn(move|| {
            //let data = Arc::clone(&data);
            //mst.test100();
            //println!("nwo sting 0");
            let temp_am:Attacks = gen_attack_table();
            let temp_cm: CommonMap = CommonMap::new();
            let temp_rndt: [[[u128; SQUARENB]; PIECENB]; COLORNB] = hash::ini_random_table();
            let temp_pt = pt_init();
            mst11.root(&temp_am, &temp_cm, &temp_rndt, &temp_pt);
            //mst.root(am, cm, ph, pctbl); //所有権を渡す
        });

        let handler12 = std::thread::spawn(move|| {
            //let data = Arc::clone(&data);
            //mst.test100();
            //println!("nwo sting 0");
            let temp_am:Attacks = gen_attack_table();
            let temp_cm: CommonMap = CommonMap::new();
            let temp_rndt: [[[u128; SQUARENB]; PIECENB]; COLORNB] = hash::ini_random_table();
            let temp_pt = pt_init();
            mst12.root(&temp_am, &temp_cm, &temp_rndt, &temp_pt);
            //mst.root(am, cm, ph, pctbl); //所有権を渡す
        });

        let handler13 = std::thread::spawn(move|| {
            //let data = Arc::clone(&data);
            //mst.test100();
            //println!("nwo sting 0");
            let temp_am:Attacks = gen_attack_table();
            let temp_cm: CommonMap = CommonMap::new();
            let temp_rndt: [[[u128; SQUARENB]; PIECENB]; COLORNB] = hash::ini_random_table();
            let temp_pt = pt_init();
            mst13.root(&temp_am, &temp_cm, &temp_rndt, &temp_pt);
            //mst.root(am, cm, ph, pctbl); //所有権を渡す
        });

        let handler14 = std::thread::spawn(move|| {
            //let data = Arc::clone(&data);
            //mst.test100();
            //println!("nwo sting 0");
            let temp_am:Attacks = gen_attack_table();
            let temp_cm: CommonMap = CommonMap::new();
            let temp_rndt: [[[u128; SQUARENB]; PIECENB]; COLORNB] = hash::ini_random_table();
            let temp_pt = pt_init();
            mst14.root(&temp_am, &temp_cm, &temp_rndt, &temp_pt);
            //mst.root(am, cm, ph, pctbl); //所有権を渡す
        });

        str_sfen_vec.clear();
        let mut str_sfen_vec2:Vec<String> = vec!{};
        str_sfen_vec2.clear();
        let mut vec_thread_id: Vec<usize> = vec![];
        let mut vec_result_search: Vec<String> = vec![];
        let mut mate_flag = false;
        // the loop of searching
        loop {
            //println!("{}", duration);
            //println!("{}", self.search_time_limit);
            //println!("china2");
            if mate_flag {
                // ToDo: モンテカルロ木探索のスレッドを全部終了させる。
                println!("stop mcts");
                let str_abort:String = String::from("abort!");
                th0_sa.send(str_abort.clone());
                yield_now();
                th1_sa.send(str_abort.clone());
                yield_now();
                th2_sa.send(str_abort.clone());
                yield_now();
                th3_sa.send(str_abort.clone());
                yield_now();
                th4_sa.send(str_abort.clone());
                yield_now();
                th5_sa.send(str_abort.clone());
                yield_now();
                th6_sa.send(str_abort.clone());
                yield_now();
                th7_sa.send(str_abort.clone());
                yield_now();
                th8_sa.send(str_abort.clone());
                yield_now();
                th9_sa.send(str_abort.clone());
                yield_now();
                th10_sa.send(str_abort.clone());
                yield_now();
                th11_sa.send(str_abort.clone());
                yield_now();
                th12_sa.send(str_abort.clone());
                yield_now();
                th13_sa.send(str_abort.clone());
                yield_now();
                let ten_millis = Duration::from_millis(5);
                //let now = Instant::now();
                thread::sleep(ten_millis);
            }
            
            let duration = local_sw.elapsed().as_millis() as u32;
            // バッファは必要か？
            if local_search_time_limit < duration {
                // ToDo: 受け取った探索結果をコンテナに積む処理を書く。
                //       テキストファイルに探索結果を書き出す処理を書く。
                /*loop {
                    
                    if handler.is_finished() && handler2.is_finished() && handler3.is_finished() && handler4.is_finished() && handler5.is_finished() && handler6.is_finished() && handler_m0.is_finished() && handler_m1.is_finished() {
                        break;
                    }
                }*/
                //println!("0");
                yield_now();
                handler.join();
                //println!("1");
                yield_now();
                handler2.join();
                //println!("2");
                yield_now();
                handler3.join();
                //println!("3");
                yield_now();
                handler4.join();
                //println!("4");
                yield_now();
                handler5.join();
                //println!("5");
                yield_now();
                handler6.join();
                //println!("6");
                yield_now();
                handler7.join();
                //println!("7");
                yield_now();
                handler8.join();
                //println!("8");
                yield_now();
                handler9.join();
                //println!("9");
                yield_now();
                handler10.join();
                //println!("10");
                yield_now();
                handler11.join();
                //println!("11");
                yield_now();
                handler12.join();
                //println!("12");
                yield_now();
                handler13.join();
                //println!("13");
                yield_now();
                handler14.join();
                //println!("14");
                yield_now();
                if mate_search_flag {
                    handler_m0.join();
                    //println!("1");
                    yield_now();
                    handler_m1.join();
                    //println!("2");
                    yield_now();
                }
                
                // ToDo: 後で詰み探索のハンドラーのjoin()を入れる。
                let ret0 = th0_rr.try_recv();
                if ret0.is_ok() {
                    let ret00 = ret0.unwrap();
                    //println!("received from th0.");
                    //println!("{}", &ret00);
                    vec_result_search.push(ret00);
                }
                let ret1 = th1_rr.try_recv();
                if ret1.is_ok() {
                    let ret01 = ret1.unwrap();
                    //println!("received from th1.");
                    //println!("{}", &ret01);
                    vec_result_search.push(ret01);
                }
                let ret2 = th2_rr.try_recv();
                if ret2.is_ok() {
                    let ret02 = ret2.unwrap();
                    //println!("received from th2.");
                    //println!("{}", &ret01);
                    vec_result_search.push(ret02);
                }
                let ret3 = th3_rr.try_recv();
                if ret3.is_ok() {
                    let ret03 = ret3.unwrap();
                    //println!("received from th3.");
                    //println!("{}", &ret01);
                    vec_result_search.push(ret03);
                }
                let ret4 = th4_rr.try_recv();
                if ret4.is_ok() {
                    let ret04 = ret4.unwrap();
                    //println!("received from th4.");
                    //println!("{}", &ret01);
                    vec_result_search.push(ret04);
                }
                let ret5 = th5_rr.try_recv();
                if ret5.is_ok() {
                    let ret05 = ret5.unwrap();
                    //println!("received from th5.");
                    //println!("{}", &ret01);
                    vec_result_search.push(ret05);
                }
                let ret6 = th6_rr.try_recv();
                if ret6.is_ok() {
                    let ret06 = ret6.unwrap();
                    //println!("received from th6.");
                    //println!("{}", &ret01);
                    vec_result_search.push(ret06);
                }
                let ret7 = th7_rr.try_recv();
                if ret7.is_ok() {
                    let ret07 = ret7.unwrap();
                    //println!("received from th7.");
                    //println!("{}", &ret01);
                    vec_result_search.push(ret07);
                }
                let ret8 = th8_rr.try_recv();
                if ret8.is_ok() {
                    let ret08 = ret8.unwrap();
                    //println!("received from th8.");
                    //println!("{}", &ret01);
                    vec_result_search.push(ret08);
                }
                let ret9 = th9_rr.try_recv();
                if ret9.is_ok() {
                    let ret09 = ret9.unwrap();
                    //println!("received from th9.");
                    //println!("{}", &ret01);
                    vec_result_search.push(ret09);
                }
                let ret10 = th10_rr.try_recv();
                if ret10.is_ok() {
                    let ret10 = ret10.unwrap();
                    //println!("received from th10.");
                    //println!("{}", &ret01);
                    vec_result_search.push(ret10);
                }
                let ret11 = th11_rr.try_recv();
                if ret11.is_ok() {
                    let ret11 = ret11.unwrap();
                    //println!("received from th11.");
                    //println!("{}", &ret01);
                    vec_result_search.push(ret11);
                }
                let ret12 = th12_rr.try_recv();
                if ret12.is_ok() {
                    let ret12 = ret12.unwrap();
                    //println!("received from th12.");
                    //println!("{}", &ret01);
                    vec_result_search.push(ret12);
                }
                let ret13 = th13_rr.try_recv();
                if ret13.is_ok() {
                    let ret13 = ret13.unwrap();
                    //println!("received from th13.");
                    //println!("{}", &ret01);
                    vec_result_search.push(ret13);
                }
                /*for v in vec_result_search.clone() {
                    println!("{}", &v);
                }*/
                break;
            }
            //println!("china");
            /*if handler.is_finished() {
                println!("china2");
                break;
            }*/
            //println!("japan");
            let a = th0_r2.try_recv();// Result<String, TryRecvError>
            let a_0 = th1_r2.try_recv();
            let a_1 = th2_r2.try_recv();
            let a_2 = th3_r2.try_recv();
            let a_3 = th4_r2.try_recv();
            let a_4 = th5_r2.try_recv();
            let a_5 = th6_r2.try_recv();
            let a_6 = th7_r2.try_recv();
            let a_7 = th8_r2.try_recv();
            let a_8 = th9_r2.try_recv();
            let a_9 = th10_r2.try_recv();
            let a_10 = th11_r2.try_recv();
            let a_11 = th12_r2.try_recv();
            let a_12 = th13_r2.try_recv();
            let a_m_0 = thm0_r0.try_recv();
            let a_m_1 = thm1_r0.try_recv();
            let mut bs: usize = 0;
            let mut b_index: usize = 0;
            //let dur = Duration::from_millis(1);
            //thread::sleep(dur);
            /*if !a.is_ok() {
                //println!("jjj");
                continue;
            }
            else*/ 
            let flag_th0 = a.is_ok();
            let flag_th1: bool = a_0.is_ok();
            let flag_th2: bool = a_1.is_ok();
            let flag_th3: bool = a_2.is_ok();
            let flag_th4: bool = a_3.is_ok();
            let flag_th5: bool = a_4.is_ok();
            let flag_th6: bool = a_5.is_ok();
            let flag_th7: bool = a_6.is_ok();
            let flag_th8: bool = a_7.is_ok();
            let flag_th9: bool = a_8.is_ok();
            let flag_th10: bool = a_9.is_ok();
            let flag_th11: bool = a_10.is_ok();
            let flag_th12: bool = a_11.is_ok();
            let flag_th13: bool = a_12.is_ok();
            let flag_thm0 = a_m_0.is_ok();
            let flag_thm1 = a_m_1.is_ok();

            if flag_thm0 || flag_thm1 {
                if flag_thm0 {
                    let a_m2 = a_m_0.unwrap();
                    if &a_m2 != "" {
                        mate_flag = true;
                        vec_result_mate[z] = true;
                        vec_mate_pv[z] = a_m2;
                        println!("mate in task0");
                        continue;
                    }
                    else {
                        mate_search_flag = false;
                    }
                }
                else {
                    if flag_thm1 {
                        let a_m2 = a_m_1.unwrap();
                        if &a_m2 != "" {
                            mate_flag = true;
                            vec_result_mate2[z] = true;
                            vec_mate_pv2[z] = a_m2 ;
                            println!("mate in task1");
                            continue;
                        }
                        else {
                            mate_search_flag = false;
                        }
                    }
                }
            }

            //println!("Main Loop");
            
            if flag_th0 || flag_th1 || flag_th2 || flag_th3 || flag_th4 || flag_th5 || flag_th6 || flag_th7 || flag_th8 || flag_th9 || flag_th10 || flag_th11 || flag_th12 || flag_th13 {
                //println!("lll");
                if flag_th0 {
                    let a2 = a.unwrap();
                    str_sfen_vec.push(a2);
                    //vec_thread_id.push(0);
                    bs += 1;
                }
                //let aa = a2.as_str();
                //str_sfen_vec.push(a2);
                if flag_th1 {
                    let a2 = a_0.unwrap();
                    str_sfen_vec.push(a2);
                    //vec_thread_id.push(1);
                    bs += 1;
                }
                if flag_th2 {
                    let a2 = a_1.unwrap();
                    str_sfen_vec.push(a2);
                    //vec_thread_id.push(1);
                    bs += 1;
                }
                if flag_th3 {
                    let a2 = a_2.unwrap();
                    str_sfen_vec.push(a2);
                    //vec_thread_id.push(1);
                    bs += 1;
                }
                if flag_th4 {
                    let a2 = a_3.unwrap();
                    str_sfen_vec.push(a2);
                    //vec_thread_id.push(1);
                    bs += 1;
                }
                if flag_th5 {
                    let a2 = a_4.unwrap();
                    str_sfen_vec.push(a2);
                    //vec_thread_id.push(1);
                    bs += 1;
                }
                if flag_th6 {
                    let a2 = a_5.unwrap();
                    str_sfen_vec.push(a2);
                    //vec_thread_id.push(1);
                    bs += 1;
                }
                if flag_th7 {
                    let a2 = a_6.unwrap();
                    str_sfen_vec.push(a2);
                    //vec_thread_id.push(1);
                    bs += 1;
                }
                if flag_th8 {
                    let a2 = a_7.unwrap();
                    str_sfen_vec.push(a2);
                    //vec_thread_id.push(1);
                    bs += 1;
                }
                if flag_th9 {
                    let a2 = a_8.unwrap();
                    str_sfen_vec.push(a2);
                    //vec_thread_id.push(1);
                    bs += 1;
                }
                if flag_th10 {
                    let a2 = a_9.unwrap();
                    str_sfen_vec.push(a2);
                    //vec_thread_id.push(1);
                    bs += 1;
                }
                if flag_th11 {
                    let a2 = a_10.unwrap();
                    str_sfen_vec.push(a2);
                    //vec_thread_id.push(1);
                    bs += 1;
                }
                if flag_th12 {
                    let a2 = a_11.unwrap();
                    str_sfen_vec.push(a2);
                    //vec_thread_id.push(1);
                    bs += 1;
                }
                if flag_th13 {
                    let a2 = a_12.unwrap();
                    str_sfen_vec.push(a2);
                    //vec_thread_id.push(1);
                    bs += 1;
                }
                let str_refs: Vec<&str> = str_sfen_vec.iter()
                    .map(|s| s.as_str()) // String → &str
                    .collect();
                let x0 = make_input_features4(str_refs, &am, cm, ph);
                let x: Vec<f32> = x0
                .iter()
                .flatten()
                .flatten()
                .copied()
                .collect();
                //let input3 = ndarray::Array4::<f32>::from_shape_vec([1,105,9,9], x).unwrap();
                let input3 = ndarray::Array4::<f32>::from_shape_vec([16,105,9,9], x).unwrap();
                //let input2 = ndarray::Array4::<f32>::zeros((1, 105, 9, 9));
                let mut input4 = TensorRef::from_array_view(&input3).unwrap();
                //let mut input2 = TensorRef::from_array_view(&input).unwrap();
                let vy = ms.value.run(ort::inputs![input4.clone()]).unwrap();
                let vy2 = &vy[0].try_extract_tensor::<f32>().unwrap();
                /*if bs == 2 {
                    let a = 0;
                    println!("{}", a);
                    println!("{}", vy.iter().len());
                    println!("{}", str_sfen_vec.len());
                    println!("{}", vy[0].shape());
                }*/
                if flag_th0 {
                    //println!("flag_th0 {}", bs);
                    //let vy2 = &vy[b_index].try_extract_tensor::<f32>().unwrap();
                    let vy3 = vy2.clone().1[b_index];
                    let vy4 = f64::from(sigmoid(vy3));
                    //let vy4 = f64::from(vy3);
                    let svv = vy4.to_string();
                    let _ = th0_s3.send(svv);
                    b_index += 1
                }
                if flag_th1 {
                    //println!("flag_th1 {}", bs);
                    //let vy2 = &vy[b_index].try_extract_tensor::<f32>().unwrap();
                    let vy3 = vy2.clone().1[b_index];
                    let vy4 = f64::from(sigmoid(vy3));
                    //let vy4 = f64::from(vy3);
                    let svv = vy4.to_string();
                    let _ = th1_s3.send(svv);
                    b_index += 1;
                }
                if flag_th2 {
                    //println!("flag_th1 {}", bs);
                    //let vy2 = &vy[b_index].try_extract_tensor::<f32>().unwrap();
                    let vy3 = vy2.clone().1[b_index];
                    let vy4 = f64::from(sigmoid(vy3));
                    //let vy4 = f64::from(vy3);
                    let svv = vy4.to_string();
                    let _ = th2_s3.send(svv);
                }
                if flag_th3 {
                    //println!("flag_th1 {}", bs);
                    //let vy2 = &vy[b_index].try_extract_tensor::<f32>().unwrap();
                    let vy3 = vy2.clone().1[b_index];
                    let vy4 = f64::from(sigmoid(vy3));
                    //let vy4 = f64::from(vy3);
                    let svv = vy4.to_string();
                    let _ = th3_s3.send(svv);
                }
                if flag_th4 {
                    //println!("flag_th1 {}", bs);
                    //let vy2 = &vy[b_index].try_extract_tensor::<f32>().unwrap();
                    let vy3 = vy2.clone().1[b_index];
                    let vy4 = f64::from(sigmoid(vy3));
                    //let vy4 = f64::from(vy3);
                    let svv = vy4.to_string();
                    let _ = th4_s3.send(svv);
                }
                if flag_th5 {
                    //println!("flag_th1 {}", bs);
                    //let vy2 = &vy[b_index].try_extract_tensor::<f32>().unwrap();
                    let vy3 = vy2.clone().1[b_index];
                    let vy4 = f64::from(sigmoid(vy3));
                    //let vy4 = f64::from(vy3);
                    let svv = vy4.to_string();
                    let _ = th5_s3.send(svv);
                }
                if flag_th6 {
                    //println!("flag_th1 {}", bs);
                    //let vy2 = &vy[b_index].try_extract_tensor::<f32>().unwrap();
                    let vy3 = vy2.clone().1[b_index];
                    let vy4 = f64::from(sigmoid(vy3));
                    //let vy4 = f64::from(vy3);
                    let svv = vy4.to_string();
                    let _ = th6_s3.send(svv);
                }
                if flag_th7 {
                    //println!("flag_th1 {}", bs);
                    //let vy2 = &vy[b_index].try_extract_tensor::<f32>().unwrap();
                    let vy3 = vy2.clone().1[b_index];
                    let vy4 = f64::from(sigmoid(vy3));
                    //let vy4 = f64::from(vy3);
                    let svv = vy4.to_string();
                    let _ = th7_s3.send(svv);
                }
                if flag_th8 {
                    //println!("flag_th1 {}", bs);
                    //let vy2 = &vy[b_index].try_extract_tensor::<f32>().unwrap();
                    let vy3 = vy2.clone().1[b_index];
                    let vy4 = f64::from(sigmoid(vy3));
                    //let vy4 = f64::from(vy3);
                    let svv = vy4.to_string();
                    let _ = th8_s3.send(svv);
                }
                if flag_th9 {
                    //println!("flag_th1 {}", bs);
                    //let vy2 = &vy[b_index].try_extract_tensor::<f32>().unwrap();
                    let vy3 = vy2.clone().1[b_index];
                    let vy4 = f64::from(sigmoid(vy3));
                    //let vy4 = f64::from(vy3);
                    let svv = vy4.to_string();
                    let _ = th9_s3.send(svv);
                }
                if flag_th10 {
                    //println!("flag_th1 {}", bs);
                    //let vy2 = &vy[b_index].try_extract_tensor::<f32>().unwrap();
                    let vy3 = vy2.clone().1[b_index];
                    let vy4 = f64::from(sigmoid(vy3));
                    //let vy4 = f64::from(vy3);
                    let svv = vy4.to_string();
                    let _ = th10_s3.send(svv);
                }
                if flag_th11 {
                    //println!("flag_th1 {}", bs);
                    //let vy2 = &vy[b_index].try_extract_tensor::<f32>().unwrap();
                    let vy3 = vy2.clone().1[b_index];
                    let vy4 = f64::from(sigmoid(vy3));
                    //let vy4 = f64::from(vy3);
                    let svv = vy4.to_string();
                    let _ = th11_s3.send(svv);
                }
                if flag_th12 {
                    //println!("flag_th1 {}", bs);
                    //let vy2 = &vy[b_index].try_extract_tensor::<f32>().unwrap();
                    let vy3 = vy2.clone().1[b_index];
                    let vy4 = f64::from(sigmoid(vy3));
                    //let vy4 = f64::from(vy3);
                    let svv = vy4.to_string();
                    let _ = th12_s3.send(svv);
                }
                if flag_th13 {
                    //println!("flag_th1 {}", bs);
                    //let vy2 = &vy[b_index].try_extract_tensor::<f32>().unwrap();
                    let vy3 = vy2.clone().1[b_index];
                    let vy4 = f64::from(sigmoid(vy3));
                    //let vy4 = f64::from(vy3);
                    let svv = vy4.to_string();
                    let _ = th13_s3.send(svv);
                }
                /*let vy2 = &vy[0].try_extract_tensor::<f32>().unwrap();
                let vy3 = vy2.clone().1[0];
                let vy4 = f64::from(sigmoid(vy3));
                let svv = vy4.to_string();
                let res_v = th0_s3.send(svv);*/
                str_sfen_vec.clear();
            }

            //vec_thread_id.clear();

            // ToDo: Policy Networkでdenomiを考慮する。
            let b:Result<String, TryRecvError> = th0_r0.try_recv();
            let b_0 = th1_r0.try_recv();
            let b_1 = th2_r0.try_recv();
            let b_2 = th3_r0.try_recv();
            let b_3 = th4_r0.try_recv();
            let b_4 = th5_r0.try_recv();
            let b_5 = th6_r0.try_recv();
            let b_6 = th7_r0.try_recv();
            let b_7 = th8_r0.try_recv();
            let b_8 = th9_r0.try_recv();
            let b_9 = th10_r0.try_recv();
            let b_10 = th11_r0.try_recv();
            let b_11 = th12_r0.try_recv();
            let b_12 = th13_r0.try_recv();
            bs = 0;
            b_index = 0;
            let flag_th0 = b.is_ok();
            let flag_th1: bool = b_0.is_ok();
            let flag_th2: bool = b_1.is_ok();
            let flag_th3: bool = b_2.is_ok();
            let flag_th4: bool = b_3.is_ok();
            let flag_th5: bool = b_4.is_ok();
            let flag_th6: bool = b_5.is_ok();
            let flag_th7: bool = b_6.is_ok();
            let flag_th8: bool = b_7.is_ok();
            let flag_th9: bool = b_8.is_ok();
            let flag_th10: bool = b_9.is_ok();
            let flag_th11: bool = b_10.is_ok();
            let flag_th12: bool = b_11.is_ok();
            let flag_th13: bool = b_12.is_ok();

            if flag_th0 || flag_th1 || flag_th2 || flag_th3 || flag_th4 || flag_th5 || flag_th6 || flag_th7 || flag_th8 || flag_th9 || flag_th10 || flag_th11 || flag_th12 || flag_th13 {
                if flag_th0 {
                    let a2 = b.clone().unwrap();
                    str_sfen_vec2.push(a2);
                    vec_thread_id.push(0);
                    bs += 1;
                }
                //let aa = a2.as_str();
                //str_sfen_vec.push(a2);
                if flag_th1 {
                    let a2 = b_0.clone().unwrap();
                    str_sfen_vec2.push(a2);
                    vec_thread_id.push(1);
                    bs += 1;
                }
                if flag_th2 {
                    let a2 = b_1.clone().unwrap();
                    str_sfen_vec2.push(a2);
                    vec_thread_id.push(2);
                    bs += 1;
                }
                if flag_th3 {
                    let a2 = b_2.clone().unwrap();
                    str_sfen_vec2.push(a2);
                    vec_thread_id.push(3);
                    bs += 1;
                }
                if flag_th4 {
                    let a2 = b_3.clone().unwrap();
                    str_sfen_vec2.push(a2);
                    vec_thread_id.push(4);
                    bs += 1;
                }
                if flag_th5 {
                    let a2 = b_4.clone().unwrap();
                    str_sfen_vec2.push(a2);
                    vec_thread_id.push(5);
                    bs += 1;
                }
                if flag_th6 {
                    let a2 = b_5.clone().unwrap();
                    str_sfen_vec2.push(a2);
                    vec_thread_id.push(6);
                    bs += 1;
                }
                if flag_th7 {
                    let a2 = b_6.clone().unwrap();
                    str_sfen_vec2.push(a2);
                    vec_thread_id.push(7);
                    bs += 1;
                }
                if flag_th8 {
                    let a2 = b_7.clone().unwrap();
                    str_sfen_vec2.push(a2);
                    vec_thread_id.push(8);
                    bs += 1;
                }
                if flag_th9 {
                    let a2 = b_8.clone().unwrap();
                    str_sfen_vec2.push(a2);
                    vec_thread_id.push(9);
                    bs += 1;
                }
                if flag_th10 {
                    let a2 = b_9.clone().unwrap();
                    str_sfen_vec2.push(a2);
                    vec_thread_id.push(10);
                    bs += 1;
                }
                if flag_th11 {
                    let a2 = b_10.clone().unwrap();
                    str_sfen_vec2.push(a2);
                    vec_thread_id.push(11);
                    bs += 1;
                }
                if flag_th12 {
                    let a2 = b_11.clone().unwrap();
                    str_sfen_vec2.push(a2);
                    vec_thread_id.push(12);
                    bs += 1;
                }
                if flag_th13 {
                    let a2 = b_12.clone().unwrap();
                    str_sfen_vec2.push(a2);
                    vec_thread_id.push(13);
                    bs += 1;
                }
                let mut vec_colors = vec![];

                let mut a2:String;
                let mut temp_c:usize = BLACK as usize;
                if flag_th0 {
                    a2 = b.unwrap();
                    
                    if a2.contains('w') {
                        temp_c = WHITE as usize;
                    }
                    vec_colors.push(temp_c);
                }
                if flag_th1 {
                    a2 = b_0.unwrap();
                    temp_c = BLACK as usize;
                    if a2.contains('w') {
                        temp_c = WHITE as usize;
                    }
                    vec_colors.push(temp_c);
                }
                if flag_th2 {
                    a2 = b_1.unwrap();
                    temp_c = BLACK as usize;
                    if a2.contains('w') {
                        temp_c = WHITE as usize;
                    }
                    vec_colors.push(temp_c);
                }
                if flag_th3 {
                    a2 = b_2.unwrap();
                    temp_c = BLACK as usize;
                    if a2.contains('w') {
                        temp_c = WHITE as usize;
                    }
                    vec_colors.push(temp_c);
                }
                if flag_th4 {
                    a2 = b_3.unwrap();
                    temp_c = BLACK as usize;
                    if a2.contains('w') {
                        temp_c = WHITE as usize;
                    }
                    vec_colors.push(temp_c);
                }
                if flag_th5 {
                    a2 = b_4.unwrap();
                    temp_c = BLACK as usize;
                    if a2.contains('w') {
                        temp_c = WHITE as usize;
                    }
                    vec_colors.push(temp_c);
                }
                if flag_th6 {
                    a2 = b_5.unwrap();
                    temp_c = BLACK as usize;
                    if a2.contains('w') {
                        temp_c = WHITE as usize;
                    }
                    vec_colors.push(temp_c);
                }
                if flag_th7 {
                    a2 = b_6.unwrap();
                    temp_c = BLACK as usize;
                    if a2.contains('w') {
                        temp_c = WHITE as usize;
                    }
                    vec_colors.push(temp_c);
                }
                if flag_th8 {
                    a2 = b_7.unwrap();
                    temp_c = BLACK as usize;
                    if a2.contains('w') {
                        temp_c = WHITE as usize;
                    }
                    vec_colors.push(temp_c);
                }
                if flag_th9 {
                    a2 = b_8.unwrap();
                    temp_c = BLACK as usize;
                    if a2.contains('w') {
                        temp_c = WHITE as usize;
                    }
                    vec_colors.push(temp_c);
                }
                if flag_th10 {
                    a2 = b_9.unwrap();
                    temp_c = BLACK as usize;
                    if a2.contains('w') {
                        temp_c = WHITE as usize;
                    }
                    vec_colors.push(temp_c);
                }
                if flag_th11 {
                    a2 = b_10.unwrap();
                    temp_c = BLACK as usize;
                    if a2.contains('w') {
                        temp_c = WHITE as usize;
                    }
                    vec_colors.push(temp_c);
                }
                if flag_th12 {
                    a2 = b_11.unwrap();
                    temp_c = BLACK as usize;
                    if a2.contains('w') {
                        temp_c = WHITE as usize;
                    }
                    vec_colors.push(temp_c);
                }
                if flag_th13 {
                    a2 = b_12.unwrap();
                    temp_c = BLACK as usize;
                    if a2.contains('w') {
                        temp_c = WHITE as usize;
                    }
                    vec_colors.push(temp_c);
                }
                //let aa = a2.as_str();
                //println!("nwo sting 222");
                //println!("{}", aa);
                //println!("temp_c={}", temp_c);

                //str_sfen_vec2.push(a2);
                let str_refs: Vec<&str> = str_sfen_vec2.iter()
                    .map(|s| s.as_str()) // String → &str
                    .collect();
                let x0 = make_input_features4(str_refs, &am, cm, ph);
                let x: Vec<f32> = x0
                .iter()
                .flatten()
                .flatten()
                .copied()
                .collect();
                let input3 = ndarray::Array4::<f32>::from_shape_vec([16,105,9,9], x).unwrap();
                //let input2 = ndarray::Array4::<f32>::zeros((1, 105, 9, 9));
                let mut input4 = TensorRef::from_array_view(&input3).unwrap();
                let py = ms.policy2.run(ort::inputs![input4.clone()]).unwrap();
                let py2 = &py[0].try_extract_tensor::<f32>().unwrap();
                let py3 = py2.clone().1;
                //let py4 = f64::from(sigmoid(py3));
                //let svv = py4.to_string();
                //let res_p = th0_s1.send(svv);
                //println!("tosu");
                //println!("{}", str_sfen_vec2.len());
                let mut temp_index: usize = 0;
                for ts in str_sfen_vec2.clone() {
                    let ts2 = ts.as_str();
                    let mut temp_bt = sfen::to_board(ts2, &am, cm, ph);
                    let mut temp_moves:Vec<u32> = vec![];
                    temp_c = vec_colors[temp_index];
                    if is_attacked(&temp_bt, temp_bt.sq_king[temp_c] as i8, temp_c as i8, &am) == 0 {
                        let no_capture_moves = gen_nocap(&temp_bt, &am);
                        let capture_moves = gen_cap(&temp_bt, &am);
                        let drop_moves = gen_drop(&mut temp_bt, &am);
                        for v in no_capture_moves {
                            temp_moves.push(v);
                        }
                        for v in capture_moves {
                            temp_moves.push(v);
                        }
                        for v in drop_moves {
                            temp_moves.push(v);
                        }
                        //println!("gen normal");
                    }
                    else {
                        //println!("nwo sting2");
                        let evasion_moves = gen_evasion(&mut temp_bt, &am, ph);
                        for v in evasion_moves {
                            temp_moves.push(v);
                        }
                        //println!("gen evasion");
                    }
                    let mut legal_moves2:Vec<u32> = vec![];
                    let mut labels2:Vec<u16> = vec![];
                    let mut policy_values2:Vec<f32> = vec![];
                    let mut temp_policy_values2:Vec<f32> = vec![];
                    let mut max_value2:f32 = record_pv;
                    let mut max_index2 = 0;
                    let mut index2 = 0;
                    let mut record_index2 = index2;
                    let mut denomi2:f32 = 0.0;
                    for v in temp_moves.clone() {
                        if is_move_valid(&mut temp_bt, v, &am, cm, ph) {
                            legal_moves2.push(v);
                            let cl = make_output_label(v);
                            labels2.push(cl);
                            //let pv = sigmoid(py3[cl as usize]);
                            let pv = py3[cl as usize];
                            policy_values2.push(pv);
                            temp_policy_values2.push(pv);
                            //.push(true);
                            /*if pv > record_pv {
                                record_rank += 1;
                            }*/
                            if pv > max_value2 {
                                max_value2 = pv;
                                max_index2 = index2;
                            }
                            /*if v == m {
                                record_index = index;
                            }*/
                            index2 += 1;
                        }
                        //else {
                            //is_legal.push(false);
                        //}
                        //index += 1;
                    }

                    denomi2 = max_value2;

                    let mut second_value2:f32 = f32::MIN;
                    let mut second_index2 = 0;
                    index2 = 0;

                    if legal_moves2.len() > 1 {
                        temp_policy_values2[max_index2 as usize] = f32::MIN;
                        for v in legal_moves2.clone() {
                            let pv = temp_policy_values2[index2];
                            if pv > second_value2 {
                                second_value2 = pv;
                                second_index2 = index2;
                            }
                            index2 += 1;
                        }
                        denomi2 += second_value2;
                    }

                    let mut third_value2:f32 = f32::MIN;
                    let mut third_index2 = 0;
                    index2 = 0;

                    if legal_moves2.len() > 2 {
                        temp_policy_values2[second_index2 as usize] = f32::MIN;
                        for v in legal_moves2.clone() {
                            let pv = temp_policy_values2[index2];
                            if pv > third_value2 {
                                third_value2 = pv;
                                third_index2 = index2;
                            }
                            index2 += 1;
                        }
                        denomi2 += third_value2;
                    }

                    let mut fourth_value2:f32 = f32::MIN;
                    let mut fourth_index2 = 0;
                    index2 = 0;

                    if legal_moves2.len() > 3 {
                        temp_policy_values2[third_index2 as usize] = f32::MIN;
                        for v in legal_moves2.clone() {
                            let pv = temp_policy_values2[index2];
                            if pv > fourth_value2{
                                fourth_value2 = pv;
                                fourth_index2 = index2;
                            }
                            index += 1;
                        }
                        denomi2 += fourth_value2;
                    }
                    let temp_v: f32 = policy_values2[max_index2] / denomi2;
                    let temp_v2: f32 = policy_values2[second_index2] / denomi2;
                    let temp_v3: f32 = policy_values2[third_index2] / denomi2;
                    let temp_v4: f32 = policy_values2[fourth_index2]/ denomi2;
                    let mut s0 = String::from("");
                    let mut s1 = String::from("");
                    let mut s2 = f32::to_string(&temp_v);
                    let mut s3 = String::from("");
                    let mut s4 = f32::to_string(&temp_v2);
                    let mut s5 = String::from("");
                    let mut s6 = f32::to_string(&temp_v3);
                    let mut s7 = String::from("");
                    let mut s8 = f32::to_string(&temp_v4);
                    let first_move2 = legal_moves2[max_index2];
                    s1 = move2csa(first_move2);
                    //println!("{}", move2csa(first_move2));
                    //println!("{}", move2csa(record_move));
                    if legal_moves2.len() > 1 {
                        let second_move2 = legal_moves2[second_index2];
                        s3 = move2csa(second_move2);
                        //println!("{}", move2csa(second_move2));
                        if legal_moves2.len() > 2 {
                            let third_move2 = legal_moves2[third_index2];
                            s5 = move2csa(third_move2);
                            //println!("{}", move2csa(third_move2));
                            if legal_moves2.len() > 3 {
                                let fourth_move2= legal_moves2[fourth_index2];
                                s7 = move2csa(fourth_move2);
                                //bt.root_moves.push(fourth_move);
                                //mst.bt.root_moves.push(fourth_move);
                                //println!("{}", move2csa(fourth_move2));
                            }
                        }
                    }

                    let legal_moves_length = legal_moves2.len();
                    if  legal_moves_length > 3 {
                        s0 = format!("{} {},{} {},{} {},{} {}", s1, s2, s3, s4, s5, s6, s7, s8);
                    }
                    else if legal_moves_length == 3 {
                        s0 = format!("{} {},{} {},{} {}", s1, s2, s3, s4, s5, s6);
                    }
                    else if legal_moves_length == 2 {
                        s0 = format!("{} {},{} {}", s1, s2, s3, s4);
                    }
                    else if legal_moves_length == 1 {
                        s0 = format!("{} {}", s1, s2);
                    }

                    // The format of data is as below.
                    // "7776FU 0.65,2226FU 0.25,5556FU 0.1"
                    //s0 = format!("{} {},{} {},{} {},{} {}", s1, s2, s3, s4, s5, s6, s7, s8);
                    let thread_id = vec_thread_id[temp_index];
                    let _ = match thread_id {
                        0 => {
                            th0_s1.send(s0.clone());
                        },
                        1 => {
                            th1_s1.send(s0.clone());
                        },
                        2 => {
                            th2_s1.send(s0.clone());
                        },
                        3 => {
                            th3_s1.send(s0.clone());
                        },
                        4 => {
                            th4_s1.send(s0.clone());
                        },
                        5 => {
                            th5_s1.send(s0.clone());
                        },
                        6 => {
                            th6_s1.send(s0.clone());
                        },
                        7 => {
                            th7_s1.send(s0.clone());
                        },
                        8 => {
                            th8_s1.send(s0.clone());
                        },
                        9 => {
                            th9_s1.send(s0.clone());
                        },
                        10 => {
                            th10_s1.send(s0.clone());
                        },
                        11 => {
                            th11_s1.send(s0.clone());
                        },
                        12 => {
                            th12_s1.send(s0.clone());
                        },
                        13 => {
                            th13_s1.send(s0.clone());
                        },
                        _ => { }
                    };
                    //let res_v = th0_s1.send(s0.clone());//th0_s1
                    //yield_now();
                    //let dur = Duration::from_millis(5);
                    //sleep(dur);
                    //println!("{}", s0);
                    //yield_now();
                    temp_index += 1;

                }
                //println!("yokohama");
                str_sfen_vec2.clear();
                // ToDo: Write sender channels from main thread.
            }

            /*let input = ndarray::Array4::<f32>::from_shape_vec([1,105,9,9], x).unwrap();
            println!("saitama");
            let mut input2 = TensorRef::from_array_view(&input).unwrap();
            println!("tochigi");
            let mut y = ms.value.run(ort::inputs![input2]).unwrap();
            println!("gumma");
            let y2 = &y[0].try_extract_tensor::<f32>().unwrap();
            let y3 = y2.clone().1;
            let vv = sigmoid(y3[0]);
            let svv = vv.to_string();
            println!("nwo sting 999");
            println!("{}", svv);
            let b = th0_s3.send(svv);*/
            //yield_now();
            //let dur = Duration::from_millis(30);
            //sleep(dur);
            vec_thread_id.clear();
        }
        let mut p0_0: Vec<&str> = vec![];
        let mut p1_0: Vec<u32> = vec![]; 
        let mut p2_0: Vec<f32> = vec![];
        let v: Vec<&str> = vec_result_search[0].split(',').collect();
        let mut counter2: usize = 0;
        let limit = v.clone().len();
        for j in 0..limit {
            let v2 = v[j];
            let v3:Vec<&str> = v2.split(' ').collect();
            p0_0.push(v3[0]);
            let temp_u: u32 = v3[1].parse().unwrap();
            p1_0.push(temp_u);
            let temp_f: f32 = v3[2].parse().unwrap();
            p2_0.push(temp_f);

            /*println!("{}", v2);
            if counter2 == 0 {
                // csa move
                p0_0.push(v3[0]);
            }
            else if counter2 == 1 {
                // trial count
                let temp_u: u32 = v3[1].parse().unwrap();
                p1_0.push(temp_u);
            }
            else {
                // win rate
                let temp_f: f32 = v3[2].parse().unwrap();
                p2_0.push(temp_f);
            }*/
        }
        let mut p0_1: Vec<&str> = vec![];
        let mut p1_1: Vec<u32> = vec![]; 
        let mut p2_1: Vec<f32> = vec![];
        let v: Vec<&str> = vec_result_search[1].split(',').collect();
        let mut counter2: usize = 0;
        let limit = v.clone().len();
        for j in 0..limit {
            let v2 = v[j];
            let v3:Vec<&str> = v2.split(' ').collect();
            //println!("{}", v2);
            p0_1.push(v3[0]);
            let temp_u: u32 = v3[1].parse().unwrap();
            p1_1.push(temp_u);
            let temp_f: f32 = v3[2].parse().unwrap();
            p2_1.push(temp_f);
            /*if counter2 == 0 {
                // csa move
                p0_1.push(v3[0]);
            }
            else if counter2 == 1 {
                // trial count
                let temp_u: u32 = v3[1].parse().unwrap();
                p1_1.push(temp_u);
            }
            else {
                // win rate
                let temp_f: f32 = v3[2].parse().unwrap();
                p2_1.push(temp_f);
            }*/
        }
        let mut p0_2: Vec<&str> = vec![];
        let mut p1_2: Vec<u32> = vec![]; 
        let mut p2_2: Vec<f32> = vec![];
        let v: Vec<&str> = vec_result_search[2].split(',').collect();
        let mut counter2: usize = 0;
        let limit = v.clone().len();
        for j in 0..limit {
            let v2 = v[j];
            let v3:Vec<&str> = v2.split(' ').collect();
            //println!("{}", v2);
            p0_2.push(v3[0]);
            let temp_u: u32 = v3[1].parse().unwrap();
            p1_2.push(temp_u);
            let temp_f: f32 = v3[2].parse().unwrap();
            p2_2.push(temp_f);
            /*if counter2 == 0 {
                // csa move
                p0_1.push(v3[0]);
            }
            else if counter2 == 1 {
                // trial count
                let temp_u: u32 = v3[1].parse().unwrap();
                p1_1.push(temp_u);
            }
            else {
                // win rate
                let temp_f: f32 = v3[2].parse().unwrap();
                p2_1.push(temp_f);
            }*/
        }
        let mut p0_3: Vec<&str> = vec![];
        let mut p1_3: Vec<u32> = vec![]; 
        let mut p2_3: Vec<f32> = vec![];
        let v: Vec<&str> = vec_result_search[3].split(',').collect();
        let mut counter2: usize = 0;
        let limit = v.clone().len();
        for j in 0..limit {
            let v2 = v[j];
            let v3:Vec<&str> = v2.split(' ').collect();
            //println!("{}", v2);
            p0_3.push(v3[0]);
            let temp_u: u32 = v3[1].parse().unwrap();
            p1_3.push(temp_u);
            let temp_f: f32 = v3[2].parse().unwrap();
            p2_3.push(temp_f);
            /*if counter2 == 0 {
                // csa move
                p0_1.push(v3[0]);
            }
            else if counter2 == 1 {
                // trial count
                let temp_u: u32 = v3[1].parse().unwrap();
                p1_1.push(temp_u);
            }
            else {
                // win rate
                let temp_f: f32 = v3[2].parse().unwrap();
                p2_1.push(temp_f);
            }*/
        }
        let mut p0_4: Vec<&str> = vec![];
        let mut p1_4: Vec<u32> = vec![]; 
        let mut p2_4: Vec<f32> = vec![];
        let v: Vec<&str> = vec_result_search[4].split(',').collect();
        let mut counter2: usize = 0;
        let limit = v.clone().len();
        for j in 0..limit {
            let v2 = v[j];
            let v3:Vec<&str> = v2.split(' ').collect();
            //println!("{}", v2);
            p0_4.push(v3[0]);
            let temp_u: u32 = v3[1].parse().unwrap();
            p1_4.push(temp_u);
            let temp_f: f32 = v3[2].parse().unwrap();
            p2_4.push(temp_f);
            /*if counter2 == 0 {
                // csa move
                p0_1.push(v3[0]);
            }
            else if counter2 == 1 {
                // trial count
                let temp_u: u32 = v3[1].parse().unwrap();
                p1_1.push(temp_u);
            }
            else {
                // win rate
                let temp_f: f32 = v3[2].parse().unwrap();
                p2_1.push(temp_f);
            }*/
        }
        let mut p0_5: Vec<&str> = vec![];
        let mut p1_5: Vec<u32> = vec![]; 
        let mut p2_5: Vec<f32> = vec![];
        let v: Vec<&str> = vec_result_search[5].split(',').collect();
        let mut counter2: usize = 0;
        let limit = v.clone().len();
        for j in 0..limit {
            let v2 = v[j];
            let v3:Vec<&str> = v2.split(' ').collect();
            //println!("{}", v2);
            p0_5.push(v3[0]);
            let temp_u: u32 = v3[1].parse().unwrap();
            p1_5.push(temp_u);
            let temp_f: f32 = v3[2].parse().unwrap();
            p2_5.push(temp_f);
            /*if counter2 == 0 {
                // csa move
                p0_1.push(v3[0]);
            }
            else if counter2 == 1 {
                // trial count
                let temp_u: u32 = v3[1].parse().unwrap();
                p1_1.push(temp_u);
            }
            else {
                // win rate
                let temp_f: f32 = v3[2].parse().unwrap();
                p2_1.push(temp_f);
            }*/
        }
        let mut p0_6: Vec<&str> = vec![];
        let mut p1_6: Vec<u32> = vec![]; 
        let mut p2_6: Vec<f32> = vec![];
        let v: Vec<&str> = vec_result_search[6].split(',').collect();
        let mut counter2: usize = 0;
        let limit = v.clone().len();
        for j in 0..limit {
            let v2 = v[j];
            let v3:Vec<&str> = v2.split(' ').collect();
            //println!("{}", v2);
            p0_6.push(v3[0]);
            let temp_u: u32 = v3[1].parse().unwrap();
            p1_6.push(temp_u);
            let temp_f: f32 = v3[2].parse().unwrap();
            p2_6.push(temp_f);
            /*if counter2 == 0 {
                // csa move
                p0_1.push(v3[0]);
            }
            else if counter2 == 1 {
                // trial count
                let temp_u: u32 = v3[1].parse().unwrap();
                p1_1.push(temp_u);
            }
            else {
                // win rate
                let temp_f: f32 = v3[2].parse().unwrap();
                p2_1.push(temp_f);
            }*/
        }
        let mut p0_7: Vec<&str> = vec![];
        let mut p1_7: Vec<u32> = vec![]; 
        let mut p2_7: Vec<f32> = vec![];
        let v: Vec<&str> = vec_result_search[7].split(',').collect();
        let mut counter2: usize = 0;
        let limit = v.clone().len();
        for j in 0..limit {
            let v2 = v[j];
            let v3:Vec<&str> = v2.split(' ').collect();
            //println!("{}", v2);
            p0_7.push(v3[0]);
            let temp_u: u32 = v3[1].parse().unwrap();
            p1_7.push(temp_u);
            let temp_f: f32 = v3[2].parse().unwrap();
            p2_7.push(temp_f);
            /*if counter2 == 0 {
                // csa move
                p0_1.push(v3[0]);
            }
            else if counter2 == 1 {
                // trial count
                let temp_u: u32 = v3[1].parse().unwrap();
                p1_1.push(temp_u);
            }
            else {
                // win rate
                let temp_f: f32 = v3[2].parse().unwrap();
                p2_1.push(temp_f);
            }*/
        }
        let mut p0_8: Vec<&str> = vec![];
        let mut p1_8: Vec<u32> = vec![]; 
        let mut p2_8: Vec<f32> = vec![];
        let v: Vec<&str> = vec_result_search[8].split(',').collect();
        let mut counter2: usize = 0;
        let limit = v.clone().len();
        for j in 0..limit {
            let v2 = v[j];
            let v3:Vec<&str> = v2.split(' ').collect();
            //println!("{}", v2);
            p0_8.push(v3[0]);
            let temp_u: u32 = v3[1].parse().unwrap();
            p1_8.push(temp_u);
            let temp_f: f32 = v3[2].parse().unwrap();
            p2_8.push(temp_f);
            /*if counter2 == 0 {
                // csa move
                p0_1.push(v3[0]);
            }
            else if counter2 == 1 {
                // trial count
                let temp_u: u32 = v3[1].parse().unwrap();
                p1_1.push(temp_u);
            }
            else {
                // win rate
                let temp_f: f32 = v3[2].parse().unwrap();
                p2_1.push(temp_f);
            }*/
        }
        let mut p0_9: Vec<&str> = vec![];
        let mut p1_9: Vec<u32> = vec![]; 
        let mut p2_9: Vec<f32> = vec![];
        let v: Vec<&str> = vec_result_search[9].split(',').collect();
        let mut counter2: usize = 0;
        let limit = v.clone().len();
        for j in 0..limit {
            let v2 = v[j];
            let v3:Vec<&str> = v2.split(' ').collect();
            //println!("{}", v2);
            p0_9.push(v3[0]);
            let temp_u: u32 = v3[1].parse().unwrap();
            p1_9.push(temp_u);
            let temp_f: f32 = v3[2].parse().unwrap();
            p2_9.push(temp_f);
            /*if counter2 == 0 {
                // csa move
                p0_1.push(v3[0]);
            }
            else if counter2 == 1 {
                // trial count
                let temp_u: u32 = v3[1].parse().unwrap();
                p1_1.push(temp_u);
            }
            else {
                // win rate
                let temp_f: f32 = v3[2].parse().unwrap();
                p2_1.push(temp_f);
            }*/
        }
        let mut p0_10: Vec<&str> = vec![];
        let mut p1_10: Vec<u32> = vec![]; 
        let mut p2_10: Vec<f32> = vec![];
        let v: Vec<&str> = vec_result_search[10].split(',').collect();
        let mut counter2: usize = 0;
        let limit = v.clone().len();
        for j in 0..limit {
            let v2 = v[j];
            let v3:Vec<&str> = v2.split(' ').collect();
            //println!("{}", v2);
            p0_10.push(v3[0]);
            let temp_u: u32 = v3[1].parse().unwrap();
            p1_10.push(temp_u);
            let temp_f: f32 = v3[2].parse().unwrap();
            p2_10.push(temp_f);
            /*if counter2 == 0 {
                // csa move
                p0_1.push(v3[0]);
            }
            else if counter2 == 1 {
                // trial count
                let temp_u: u32 = v3[1].parse().unwrap();
                p1_1.push(temp_u);
            }
            else {
                // win rate
                let temp_f: f32 = v3[2].parse().unwrap();
                p2_1.push(temp_f);
            }*/
        }
        let mut p0_11: Vec<&str> = vec![];
        let mut p1_11: Vec<u32> = vec![]; 
        let mut p2_11: Vec<f32> = vec![];
        let v: Vec<&str> = vec_result_search[11].split(',').collect();
        let mut counter2: usize = 0;
        let limit = v.clone().len();
        for j in 0..limit {
            let v2 = v[j];
            let v3:Vec<&str> = v2.split(' ').collect();
            //println!("{}", v2);
            p0_11.push(v3[0]);
            let temp_u: u32 = v3[1].parse().unwrap();
            p1_11.push(temp_u);
            let temp_f: f32 = v3[2].parse().unwrap();
            p2_11.push(temp_f);
            /*if counter2 == 0 {
                // csa move
                p0_1.push(v3[0]);
            }
            else if counter2 == 1 {
                // trial count
                let temp_u: u32 = v3[1].parse().unwrap();
                p1_1.push(temp_u);
            }
            else {
                // win rate
                let temp_f: f32 = v3[2].parse().unwrap();
                p2_1.push(temp_f);
            }*/
        }
        let mut p0_12: Vec<&str> = vec![];
        let mut p1_12: Vec<u32> = vec![]; 
        let mut p2_12: Vec<f32> = vec![];
        let v: Vec<&str> = vec_result_search[12].split(',').collect();
        let mut counter2: usize = 0;
        let limit = v.clone().len();
        for j in 0..limit {
            let v2 = v[j];
            let v3:Vec<&str> = v2.split(' ').collect();
            //println!("{}", v2);
            p0_12.push(v3[0]);
            let temp_u: u32 = v3[1].parse().unwrap();
            p1_12.push(temp_u);
            let temp_f: f32 = v3[2].parse().unwrap();
            p2_12.push(temp_f);
            /*if counter2 == 0 {
                // csa move
                p0_1.push(v3[0]);
            }
            else if counter2 == 1 {
                // trial count
                let temp_u: u32 = v3[1].parse().unwrap();
                p1_1.push(temp_u);
            }
            else {
                // win rate
                let temp_f: f32 = v3[2].parse().unwrap();
                p2_1.push(temp_f);
            }*/
        }
        let mut p0_13: Vec<&str> = vec![];
        let mut p1_13: Vec<u32> = vec![]; 
        let mut p2_13: Vec<f32> = vec![];
        let v: Vec<&str> = vec_result_search[12].split(',').collect();
        let mut counter2: usize = 0;
        let limit = v.clone().len();
        for j in 0..limit {
            let v2 = v[j];
            let v3:Vec<&str> = v2.split(' ').collect();
            //println!("{}", v2);
            p0_13.push(v3[0]);
            let temp_u: u32 = v3[1].parse().unwrap();
            p1_13.push(temp_u);
            let temp_f: f32 = v3[2].parse().unwrap();
            p2_13.push(temp_f);
            /*if counter2 == 0 {
                // csa move
                p0_1.push(v3[0]);
            }
            else if counter2 == 1 {
                // trial count
                let temp_u: u32 = v3[1].parse().unwrap();
                p1_1.push(temp_u);
            }
            else {
                // win rate
                let temp_f: f32 = v3[2].parse().unwrap();
                p2_1.push(temp_f);
            }*/
        }
        let mut str_result:String = String::new();
        let limit = p0_0.clone().len();
        let denomi2 = vec_result_search.clone().len();
        //println!("limit ={}", limit);
        //println!("denomi2 ={}", denomi2);
        for j in 0.. limit {
            p1_0[j] += p1_1[j] + p1_2[j] + p1_3[j] + p1_4[j] + p1_5[j] + p1_6[j] + p1_7[j] + p1_8[j] + p1_9[j] + p1_10[j] + p1_11[j] + p1_12[j] + p1_13[j];
            p2_0[j] = (p2_0[j] + p2_1[j] + p2_2[j] + p2_3[j] + p2_4[j] + p2_5[j] + p2_6[j] + p2_7[j] + p2_8[j] + p2_9[j] + p2_10[j] + p2_11[j] + p2_12[j] + p2_13[j]) / (denomi2 as f32);
        }
        //let mut vec_rank:Vec<u16> = vec![];
        for _ in 0.. limit {
            vec_rank.push(1);
        }
        for i in 0..limit {
            let base_value = p1_0[i].clone();
            for j in 0.. limit {
                if i == j {
                    continue;
                }
                if base_value < p1_0[j] {
                    vec_rank[i] += 1;
                }
            }
        }
        for i in 0.. limit {
            //println!("rank={}", vec_rank[i]);
            if vec_rank[i] == 1 {
                //vec_rank_first.push(i as u16);
            }
            else if vec_rank[i] == 2 {
                //vec_rank_second.push(i as u16);
            }
            else if vec_rank[i] == 3 {
                //vec_rank_third.push(i as u16);
            }
            else {
                //vec_rank_fourth.push(i as u16);
            }
        }
        let mut flag_acc = false;
        for i in 0.. limit {
            let mut str_accuracy: String = String::new();
            //let temp_s = rec.str_moves[j as usize];
            let mut flag = false;
            if p0_0[i] == s.to_string() {
                str_accuracy = "result= ○".to_string();
                flag = true;
            }
            else {
                str_accuracy = "result= ×".to_string();
            }
            //let temp_i = i + 1;
            let temp_i = vec_rank[i];
            if temp_i == 1 && flag{
                acc += 1;
                if bt.color.clone() == 0 {
                    b_acc += 1;
                }
                else {
                    w_acc += 1;
                }
            }
            if temp_i <= 3 && flag {
                rank_within_three += 1;
            }
            let str_i = temp_i.to_string();
            let str_candidate = format!("   候補手{}：", str_i);
            let mut str_color = String::new();
            if bt.color.clone() == 0 {
                str_color = "+".to_string();
            }
            else {
                str_color = "-".to_string();
            }
            let str_move = p0_0[i].to_string();
            let str_trial_count = format!(" 訪問回数 {} ", p1_0[i].to_string());
            let temp_win_rate = (p2_0[i] * 100.0).round() / 100.0;
            let str_win_rate = format!("勝率 {}", temp_win_rate.to_string());
            let str_temp = format!("{}{}{}{}{}{}", str_accuracy, str_candidate, str_color, str_move, str_trial_count, str_win_rate);
            vec_result.push(str_temp.clone());
            if vec_rank[i] == 1 {
                //vec_result_first.push(str_temp.clone());
                vec_result_first[z] = str_temp.clone();
                //rank_within_three += 1;
            }
            else if vec_rank[i] == 2 {
                //vec_result_second.push(str_temp.clone());
                vec_result_second[z] = str_temp.clone();
                //rank_within_three += 1;
            }
            else if vec_rank[i] == 3 {
                //vec_result_third.push(str_temp.clone());
                vec_result_third[z] = str_temp.clone();
                // += 1;
            }
            else {
                //vec_result_fourth.push(str_temp.clone());
                vec_result_fourth[z] = str_temp.clone();
            }
            println!("{}", &str_temp);
        }
        //let aaaaa = handler.join();
        //let bbbbb = aaaaa.is_ok();
        //println!("{}", bbbbb);
        //break;
        vec_rank.clear();

        bt.do_move(m, &am, ph);
    }

    let mut f_out = File::create("result_files/analyze_result.txt")?;
    //let _ = f_out.write_all(b"aaa");
    //let mut idx = 0;
    let limit = rec.str_moves.len();
    let ts :&'static str = "\n";
    let ts2 :&'static str = "ply=";
    let ts3 :&'static str = ",   ";
    let ts4 :&'static str = "プロの手=";
    let ts5 :&'static str = "   ";
    let ts6 :&'static str = "全体一致率： ";
    let ts7 :&'static str = " / ";
    let ts8 :&'static str = " %";
    let ts9 :&'static str = "先手一致率： ";
    let ts10 :&'static str = "後手一致率： ";
    let ts11 :&'static str = "候補手3位以内の率： ";
    let ts12 :&'static str = "詰みあり： ";
    let ts13 :&'static str = " ";
    let ts14 :&'static str = "+";
    let ts15 :&'static str = "-";
    let ts16 :&'static str = "result= ○   ";
    let ts17 :&'static str = "result= ×   ";
    let ts18 :&'static str = "対局日：";
    let ts19 :&'static str = "棋戦名：";
    let ts20 :&'static str = "先手：";
    let ts21 :&'static str = "後手：";

    let _ = f_out.write_all(ts18.as_bytes());
    let _ = f_out.write_all(str_date.as_bytes());
    let _ = f_out.write_all(ts.as_bytes());
    let _ = f_out.write_all(ts.as_bytes());
    let _ = f_out.write_all(ts19.as_bytes());
    let _ = f_out.write_all(str_match.as_bytes());
    let _ = f_out.write_all(ts.as_bytes());
    let _ = f_out.write_all(ts.as_bytes());
    let _ = f_out.write_all(ts20.as_bytes());
    let _ = f_out.write_all(str_black_player.as_bytes());
    let _ = f_out.write_all(ts.as_bytes());
    let _ = f_out.write_all(ts.as_bytes());
    let _ = f_out.write_all(ts21.as_bytes());
    let _ = f_out.write_all(str_white_player.as_bytes());
    let _ = f_out.write_all(ts.as_bytes());
    let _ = f_out.write_all(ts.as_bytes());

    let m0 = vec_result_first.len();
    let m1 = vec_result_second.len();
    let m2 = vec_result_third.len();
    let m3 = vec_result_fourth.len();

    println!("first={},second={},third={},fourth={}", m0, m1, m2, m3);

    let mut temp_color = 1;
    for i in 0..limit {
        temp_color ^= 1;
        let _ = f_out.write_all(ts2.as_bytes());
        let str_ply = (i+1).to_string();
        let _ = f_out.write_all(&str_ply.as_bytes());
        let _ = f_out.write_all(ts5.as_bytes());
        let _ = f_out.write_all(ts4.as_bytes());
        if temp_color == 0 {
            let _ = f_out.write_all(ts14.as_bytes());
        }
        else {
            let _ = f_out.write_all(ts15.as_bytes());
        }
        let _ = f_out.write_all(rec.str_moves[i].as_bytes());
        let _ = f_out.write_all(ts3.as_bytes());

        let len_mate0 = vec_mate_pv[i].len();
        let len_mate1 = vec_mate_pv2[i].len();

        // ToDo: PVの1手目が棋譜の手と一致するかどうかのチェックを入れる。○か×を出力する。
        // ※ 上記が残存バグ
        if vec_result_mate[i] && vec_result_mate2[i] {
            let s10 = rec.str_moves[i];
            //println!("{}", s10);
            if len_mate0 <= len_mate1 {
                let s11: Vec<_> = vec_mate_pv[i].split(',').collect();
                let s12 = s11[0];
                let s13 = &s12[1..7];
                println!("{}", s13);
                if s10 == s13 {
                    let _ = f_out.write_all(ts16.as_bytes());
                }
                else {
                    let _ = f_out.write_all(ts17.as_bytes());
                }
                let _ = f_out.write_all(ts12.as_bytes());
                let _ = f_out.write_all(vec_mate_pv[i].as_bytes());      
                let _ = f_out.write_all(ts.as_bytes());
            }
            else {
                let s11: Vec<_> = vec_mate_pv2[i].split(',').collect();
                let s12 = s11[0];
                let s13 = &s12[1..7];
                println!("{}", s13);
                if s10 == s13 {
                    let _ = f_out.write_all(ts16.as_bytes());
                }
                else {
                    let _ = f_out.write_all(ts17.as_bytes());
                }
                let _ = f_out.write_all(ts12.as_bytes());
                let _ = f_out.write_all(vec_mate_pv2[i].as_bytes());      
                let _ = f_out.write_all(ts.as_bytes());
            }
            continue;
        }

        if vec_result_mate[i] && !vec_result_mate2[i] {
            let s10 = rec.str_moves[i];
            let s11: Vec<_> = vec_mate_pv[i].split(',').collect();
            let s12 = s11[0];
            let s13 = &s12[1..7];
            println!("{}", s13);
            if s10 == s13 {
                let _ = f_out.write_all(ts16.as_bytes());
            }
            else {
                let _ = f_out.write_all(ts17.as_bytes());
            }
            let _ = f_out.write_all(ts12.as_bytes());
            let _ = f_out.write_all(vec_mate_pv[i].as_bytes());      
            let _ = f_out.write_all(ts.as_bytes());
            continue;
        }

        if !vec_result_mate[i] && vec_result_mate2[i] {
            let s10 = rec.str_moves[i];
            let s11: Vec<_> = vec_mate_pv2[i].split(',').collect();
            let s12 = s11[0];
            let s13 = &s12[1..7];
            println!("{}", s13);
            if s10 == s13 {
                let _ = f_out.write_all(ts16.as_bytes());
            }
            else {
                let _ = f_out.write_all(ts17.as_bytes());
            }
            let _ = f_out.write_all(ts12.as_bytes());
            let _ = f_out.write_all(vec_mate_pv2[i].as_bytes());      
            let _ = f_out.write_all(ts.as_bytes());
            continue;
        }

        let _ = f_out.write_all(&vec_result_first[i].as_bytes());
        if vec_result_second[i] == "" {
            let _ = f_out.write_all(ts.as_bytes());
            continue;
        }
        let _ = f_out.write_all(ts3.as_bytes());
        println!("{}, ", vec_result_first[i]);
        let _ = f_out.write_all(&vec_result_second[i].as_bytes());
        if vec_result_third[i] == "" {
            let _ = f_out.write_all(ts.as_bytes());
            continue;
        }
        let _ = f_out.write_all(ts3.as_bytes());
        println!("{}, ", vec_result_second[i]);
        let _ = f_out.write_all(&vec_result_third[i].as_bytes());
        if vec_result_fourth[i] == "" {
            let _ = f_out.write_all(ts.as_bytes());
            continue;
        }
        let _ = f_out.write_all(ts3.as_bytes());
        println!("{}, ", vec_result_third[i]);
        let _ = f_out.write_all(&vec_result_fourth[i].as_bytes());
        println!("{}", vec_result_fourth[i]);
        let _ = f_out.write_all(ts.as_bytes());
    }

    //let _ = f_out.write_all(ts.as_bytes());
    let _ = f_out.write_all(ts.as_bytes());
    let _ = f_out.write_all(ts9.as_bytes());
    let temp_denomi_acc = (limit as i32) / 2;
    let mut b_denomi_acc = temp_denomi_acc;
    if (b_denomi_acc * 2) != limit as i32 {
        b_denomi_acc += 1;
    }
    let b_molecule: i32 = b_acc;
    let b_molecule = b_molecule.to_f32();
    let mut temp_out_str = String::new();
    let str_acc00: String = b_molecule.to_string();
    let str_acc01: String = ts7.to_string();
    let str_acc02: String = b_denomi_acc.to_string();
    temp_out_str.push_str(&str_acc00);
    temp_out_str.push_str(&str_acc01);
    temp_out_str.push_str(&str_acc02);
    let _ = f_out.write_all(temp_out_str.as_bytes());
    let _ = f_out.write_all(ts13.as_bytes());
    let accuracy = (b_molecule * 100.0) / (b_denomi_acc as f32);
    let accuracy = accuracy * 100.0;
    let accuracy = accuracy.round() / 100.0;
    let str_acc = accuracy.to_string();
    let _ = f_out.write_all(str_acc.as_bytes());
    let _ = f_out.write_all(ts8.as_bytes());
    let _ = f_out.write_all(ts.as_bytes());

    let _ = f_out.write_all(ts.as_bytes());
    let _ = f_out.write_all(ts10.as_bytes());
    let w_denomi_acc = temp_denomi_acc;
    let w_molecule: i32 = w_acc;
    let w_molecule = w_molecule.to_f32();
    temp_out_str = String::new();
    let str_acc00: String = w_molecule.to_string();
    let str_acc01: String = ts7.to_string();
    let str_acc02: String = w_denomi_acc.to_string();
    temp_out_str.push_str(&str_acc00);
    temp_out_str.push_str(&str_acc01);
    temp_out_str.push_str(&str_acc02);
    let _ = f_out.write_all(temp_out_str.as_bytes());
    let _ = f_out.write_all(ts13.as_bytes());
    let accuracy = (w_molecule * 100.0) / (w_denomi_acc as f32);
    let accuracy = accuracy * 100.0;
    let accuracy = accuracy.round() / 100.0;
    let str_acc = accuracy.to_string();
    let _ = f_out.write_all(str_acc.as_bytes());
    let _ = f_out.write_all(ts8.as_bytes());
    let _ = f_out.write_all(ts.as_bytes());

    let _ = f_out.write_all(ts.as_bytes());
    let _ = f_out.write_all(ts6.as_bytes());
    let molecule: i32 = acc;
    let molecule = molecule.to_f32();
    let denomi_acc: i32 = limit as i32;
    let denomi_acc = denomi_acc.to_f32();
    temp_out_str = String::new();
    let str_acc00: String = molecule.to_string();
    let str_acc01: String = ts7.to_string();
    let str_acc02: String = denomi_acc.to_string();
    temp_out_str.push_str(&str_acc00);
    temp_out_str.push_str(&str_acc01);
    temp_out_str.push_str(&str_acc02);
    let _ = f_out.write_all(temp_out_str.as_bytes());
    let _ = f_out.write_all(ts13.as_bytes());
    let accuracy = (molecule * 100.0) / denomi_acc;
    let accuracy = accuracy * 100.0;
    let accuracy = accuracy.round() / 100.0;
    let str_acc = accuracy.to_string();
    let _ = f_out.write_all(str_acc.as_bytes());
    let _ = f_out.write_all(ts8.as_bytes());
    let _ = f_out.write_all(ts.as_bytes());

    let _ = f_out.write_all(ts.as_bytes());
    let _ = f_out.write_all(ts11.as_bytes());
    let molecule: i32 = rank_within_three;
    let molecule = molecule.to_f32();
    let denomi_within_three: i32 = limit as i32;
    let denomi_within_three = denomi_within_three.to_f32();
    temp_out_str = String::new();
    let str_acc00: String = molecule.to_string();
    let str_acc01: String = ts7.to_string();
    let str_acc02: String = denomi_within_three.to_string();
    temp_out_str.push_str(&str_acc00);
    temp_out_str.push_str(&str_acc01);
    temp_out_str.push_str(&str_acc02);
    let _ = f_out.write_all(temp_out_str.as_bytes());
    let _ = f_out.write_all(ts13.as_bytes());
    let accuracy = (molecule * 100.0) / denomi_within_three;
    let accuracy = accuracy * 100.0;
    let accuracy = accuracy.round() / 100.0;
    let str_acc = accuracy.to_string();
    let _ = f_out.write_all(str_acc.as_bytes());
    let _ = f_out.write_all(ts8.as_bytes());
    let _ = f_out.write_all(ts.as_bytes());

    let _ = f_out.write_all(ts.as_bytes());
    let engine_version :&'static str = "解析解析エンジン名：Capella Ver.1.0.0";
    let _ = f_out.write_all(engine_version.as_bytes());
    let _ = f_out.write_all(ts.as_bytes());

    //let temp_win_rate = (molecule * 100.0).round() / 100.0;
    println!("{}", accuracy);
    /*for str_out in vec_result {
        let _ = f_out.write_all(&str_out.as_bytes());
        let ts :&'static str = "\n";
        let _ = f_out.write_all(ts.as_bytes());
    }*/
    //println!("accuracy={}", acc);
    Ok(())
}
fn gen_attack_table()-> Attacks {
    let mut am: [u128; SQUARENB] = [0; 81];
    //let mut apa:[[u128; 16]; 2] = [[0;16], [0; 16]];
    let mut apa: [[[u128; 81]; 16]; 2] = [[[0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81]], [[0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81]]];
    let mut arm: [u128; SQUARENB] = [0; 81];
    let mut afm: [u128; SQUARENB] = [0; 81];
    let mut ad1m: [u128; SQUARENB] = [0; 81];
    let mut ad2m: [u128; SQUARENB] = [0; 81];
    let mut acm: [u128; SQUARENB] = [0; 81];
    let mut adm: [u128; SQUARENB] = [0; 81];
    let mut alm: [[u128; SQUARENB]; 2] = [[0; 81], [0; 81]];
    let mut aob: [[u128; SQUARENB]; SQUARENB] = [[0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81],
                                                         [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81],
                                                         [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81],
                                                         [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81],
                                                         [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81],
                                                         [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81],
                                                         [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81],
                                                         [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81],
                                                         [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81],
                                                         ];
    let mut ara:[BTreeMap<u128, u128>; SQUARENB] = [BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new()
                                                           ];
    let mut afa:[BTreeMap<u128, u128>; SQUARENB] = [BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new()
                                                           ];
    let mut ad1a:[BTreeMap<u128, u128>; SQUARENB] = [BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new()
                                                           ];
    let mut ad2a:[BTreeMap<u128, u128>; SQUARENB] = [BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new()
                                                           ];
    let mut aca:[BTreeMap<u128, u128>; SQUARENB] = [BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new()
                                                           ];

    let mut ada:[BTreeMap<u128, u128>; SQUARENB] = [BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new()
                                                           ];

    let mut ala:[[BTreeMap<u128, u128>; SQUARENB]; COLORNB] = [[BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new()
                                                           ],
                                                           [BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new()
                                                           ]];


    let mut at: Attacks = Attacks{abb_mask: am, abb_piece_attacks: apa, abb_rank_mask: arm, abb_file_mask: afm, abb_diag1_mask: ad1m, abb_diag2_mask: ad2m, abb_rank_attacks: ara, abb_file_attacks: afa, abb_diag1_attacks: ad1a, abb_diag2_attacks: ad2a, abb_cross_mask: acm, abb_diagonal_mask: adm, abb_cross_attacks: aca, abb_diagonal_attacks: ada, abb_lance_mask: alm, abb_lance_attacks: ala, abb_obstacles: aob};
    at.init();
    return at;
}
fn func(i: &i32){
}