use std::collections::BTreeMap;
use std::sync::RwLock;
use std::io::ErrorKind::IsADirectory;
use std::io::prelude::*;
use std::fs::File;
use std::{println, str, vec};
use std::path::Path;
use std::io::{self, BufRead, BufReader};
use std::string;
use crate::attacks;
use crate::board::Board;
use crate::common::{COLORNB, PIECENB, PLYMAX, SQUARENB, MOVESMAX};
use crate::csa::{csa2move, move2csa};
use crate::foo::add;
use crate::genmoves;
use crate::mate1ply;
use crate::map::CommonMap;
use crate::sfen;
use crate::sort::MoveAndScore;
use crate::piecetable;
use crate::mate;
use crate::mate::MateSearchTree;
use crate::tt;
use crate::tt::TT;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;

pub fn test_func(){
    let file_path = "files/records0.txt";
    if Path::new(file_path).exists() {
        println!("{}", file_path);

        // さらにファイルかどうかを確認（ディレクトリとの区別）
        if Path::new(file_path).is_file() {
            println!("file exists.");
        }
    } else {
        println!("{} not exists.", file_path);

        if !Path::new(file_path).exists() {
            match std::fs::write(file_path, "新規作成されたファイルです。\n") {
                Ok(_) => println!("ファイルを新規作成しました。"),
                Err(e) => eprintln!("ファイル作成に失敗しました: {}", e),
            }
        }
    }
}

fn read_file_to_vec<P: AsRef<Path>>(filename: P) -> io::Result<Vec<String>> {
    // ファイルを開く
    let file = File::open(&filename)?;
    let reader = BufReader::new(file);

    // 各行を String として Vec に格納
    let mut lines = Vec::new();
    for line_result in reader.lines() {
        match line_result {
            Ok(line) => lines.push(line),
            Err(e) => {
                eprintln!("行の読み込み中にエラー: {}", e);
                return Err(e);
            }
        }
    }
    Ok(lines)
}

pub fn test_drop(am: crate::attacks::Attacks, cm: crate::CommonMap, ph:[[[u128; SQUARENB]; PIECENB]; COLORNB]) {
    //let res = read_test_file("test_data_drop.txt", buffer, str_data);
    //println!("{}", res)
    let filename = "files/test_data_drop.txt";
    let mut data:Vec<&str> = vec![];
    
    match read_file_to_vec(filename) {
        Ok(lines) => {
            //println!("読み込んだ行数: {}", lines.len());
            let mut b = 0;
            for (i, line) in lines.iter().enumerate() {
                //println!("{}: {}", i + 1, line);
                //board.
                if b == 1 {
                    //println!("{}", line);
                    let s = line.as_str();
                    data.push(s);
                }
                b = b ^ 1;
            }

            for d in data {
                //let temp_data = data[0];
                let temp_data = d;
                //let bt = sfen::to_board("4k4/9/9/9/9/9/P1P1P1P1P/9/4K4 b P 1", &am, &cm, &ph);
                let mut bt = sfen::to_board(temp_data, &am, &cm, &ph);
                bt.color = bt.root_color;
                //let moves: [u32; 700] = [0;700];
                let moves = genmoves::gen_drop(&mut bt, &am);
                let mut s: String = String::new();
                for m in moves {
                    s += &move2csa(m);
                    s += ",";
                    //println!("{}", s);
                }
                //break;
                println!("{}", s);
                if s == "" {
                    println!("Generate No Moves.\n")
                }
            }

        }
        Err(e) => eprintln!("ファイル読み込みエラー: {}", e),
    }
    //let x = cm.int_pc["k"];
    //let bt = sfen::to_board("4k4/9/9/9/9/9/P1P1P1P1P/9/4K4 b P 1", am, cm, ph);
    //let pc = bt.board[0];
}

pub fn test_nocap(am: crate::attacks::Attacks, cm: crate::CommonMap, ph:[[[u128; SQUARENB]; PIECENB]; COLORNB]) {
    //let res = read_test_file("test_data_drop.txt", buffer, str_data);
    //println!("{}", res)
    let filename = "files/test_data_gennocap.txt";
    let mut data:Vec<&str> = vec![];
    
    match read_file_to_vec(filename) {
        Ok(lines) => {
            println!("読み込んだ行数: {}", lines.len());
            let mut b = 0;
            for (i, line) in lines.iter().enumerate() {
                println!("{}: {}", i + 1, line);
                //board.
                if b == 1 {
                    //println!("{}", line);
                    let s = line.as_str();
                    data.push(s);
                }
                b = b ^ 1;
            }

            for d in data {
                //let temp_data = data[0];
                let temp_data = d;
                //let bt = sfen::to_board("4k4/9/9/9/9/9/P1P1P1P1P/9/4K4 b P 1", &am, &cm, &ph);
                let bt = sfen::to_board(temp_data, &am, &cm, &ph);
                //let moves: [u32; 700] = [0;700];
                let moves = genmoves::gen_nocap(&bt, &am);
                let mut s: String = String::new();
                for m in moves {
                    s += &move2csa(m);
                    s += ",";
                    //println!("{}", s);
                }
                //break;
                println!("{}", s);
                if s == "" {
                    println!("Generate No Moves.\n")
                }
            }


        }
        Err(e) => eprintln!("ファイル読み込みエラー: {}", e),
    }
    //let x = cm.int_pc["k"];
    //let bt = sfen::to_board("4k4/9/9/9/9/9/P1P1P1P1P/9/4K4 b P 1", am, cm, ph);
    //let pc = bt.board[0];
}

pub fn test_cap(am: crate::attacks::Attacks, cm: crate::CommonMap, ph:[[[u128; SQUARENB]; PIECENB]; COLORNB]) {
    //let res = read_test_file("test_data_drop.txt", buffer, str_data);
    //println!("{}", res)
    let filename = "files/test_data_gencap.txt";
    let mut data:Vec<&str> = vec![];
    
    match read_file_to_vec(filename) {
        Ok(lines) => {
            println!("読み込んだ行数: {}", lines.len());
            let mut b = 0;
            for (i, line) in lines.iter().enumerate() {
                println!("{}: {}", i + 1, line);
                //board.
                if b == 1 {
                    //println!("{}", line);
                    let s = line.as_str();
                    data.push(s);
                }
                b = b ^ 1;
            }

            for d in data {
                //let temp_data = data[0];
                let temp_data = d;
                //let bt = sfen::to_board("4k4/9/9/9/9/9/P1P1P1P1P/9/4K4 b P 1", &am, &cm, &ph);
                let bt = sfen::to_board(temp_data, &am, &cm, &ph);
                //let moves: [u32; 700] = [0;700];
                let moves = genmoves::gen_cap(&bt, &am);
                let mut s: String = String::new();
                for m in moves {
                    s += &move2csa(m);
                    s += ",";
                    //println!("{}", s);
                }
                //break;
                println!("{}", s);
                if s == "" {
                    println!("Generate No Moves.\n")
                }
            }


        }
        Err(e) => eprintln!("ファイル読み込みエラー: {}", e),
    }
    //let x = cm.int_pc["k"];
    //let bt = sfen::to_board("4k4/9/9/9/9/9/P1P1P1P1P/9/4K4 b P 1", am, cm, ph);
    //let pc = bt.board[0];
}

pub fn test_evasion(am: crate::attacks::Attacks, cm: crate::CommonMap, ph:[[[u128; SQUARENB]; PIECENB]; COLORNB]) {
    //let res = read_test_file("test_data_drop.txt", buffer, str_data);
    //println!("{}", res)
    let filename = "files/test_data_evasion.txt";
    let mut data:Vec<&str> = vec![];
    
    match read_file_to_vec(filename) {
        Ok(lines) => {
            println!("読み込んだ行数: {}", lines.len());
            let mut b = 0;
            for (i, line) in lines.iter().enumerate() {
                println!("{}: {}", i + 1, line);
                //board.
                if b == 1 {
                    //println!("{}", line);
                    let s = line.as_str();
                    data.push(s);
                }
                b = b ^ 1;
            }

            let mut num = 0;
            for d in data {
                //let temp_data = data[0];
                let temp_data = d;
                //let bt = sfen::to_board("4k4/9/9/9/9/9/P1P1P1P1P/9/4K4 b P 1", &am, &cm, &ph);
                let mut bt = sfen::to_board(temp_data, &am, &cm, &ph);
                //let moves: [u32; 700] = [0;700];
                let moves = genmoves::gen_evasion(& mut bt, &am, &ph);
                let mut s: String = String::new();
                for m in moves {
                    s += &move2csa(m);
                    s += ",";
                    //println!("{}", s);
                }
                //break;
                println!("{}", s);
                if s == "" {
                    println!("Generate No Moves.\n")
                }
                num += 1;
                if num == 123{
                    s += "";
                }
            }


        }
        Err(e) => eprintln!("ファイル読み込みエラー: {}", e),
    }
    //let x = cm.int_pc["k"];
    //let bt = sfen::to_board("4k4/9/9/9/9/9/P1P1P1P1P/9/4K4 b P 1", am, cm, ph);
    //let pc = bt.board[0];
}

pub fn test_check(am: crate::attacks::Attacks, cm: crate::CommonMap, ph:[[[u128; SQUARENB]; PIECENB]; COLORNB]) {
    //let res = read_test_file("test_data_drop.txt", buffer, str_data);
    //println!("{}", res)
    //let filename = "files/test_data_check.txt";
    let filename: &str = "files/test_data_w_check_additional.txt";
    let mut data:Vec<&str> = vec![];
    
    match read_file_to_vec(filename) {
        Ok(lines) => {
            println!("読み込んだ行数: {}", lines.len());
            let mut b = 0;
            for (i, line) in lines.iter().enumerate() {
                println!("{}: {}", i + 1, line);
                //board.
                if b == 1 {
                    //println!("{}", line);
                    let s = line.as_str();
                    data.push(s);
                }
                b = b ^ 1;
            }

            let mut num = 0;
            for d in data {
                //let temp_data = data[0];
                let temp_data = d;
                //let bt = sfen::to_board("4k4/9/9/9/9/9/P1P1P1P1P/9/4K4 b P 1", &am, &cm, &ph);
                let mut bt = sfen::to_board(temp_data, &am, &cm, &ph);
                //let moves: [u32; 700] = [0;700];
                let moves = genmoves::gen_check(&mut bt, &am);
                let mut s: String = String::new();
                for m in moves {
                    s += &move2csa(m);
                    s += ",";
                    //println!("{}", s);
                }
                //break;
                println!("{}", s);
                if s == "" {
                    println!("Generate No Moves.\n")
                }
                num += 1;
                if num == 129{
                    s += "";
                }
            }


        }
        Err(e) => eprintln!("ファイル読み込みエラー: {}", e),
    }
    //let x = cm.int_pc["k"];
    //let bt = sfen::to_board("4k4/9/9/9/9/9/P1P1P1P1P/9/4K4 b P 1", am, cm, ph);
    //let pc = bt.board[0];
}

pub fn test_mate1ply(am: crate::attacks::Attacks, cm: crate::CommonMap, ph:[[[u128; SQUARENB]; PIECENB]; COLORNB], pt: [BTreeMap<i8, Vec<i8>>; 2]) {
    //let res = read_test_file("test_data_drop.txt", buffer, str_data);
    //println!("{}", res)
    //let filename = "files/test_data_check.txt";
    let filename: &str = "files/test_data_w_mate1ply.txt";
    let mut data:Vec<&str> = vec![];
    
    match read_file_to_vec(filename) {
        Ok(lines) => {
            println!("読み込んだ行数: {}", lines.len());
            let mut b = 0;
            for (i, line) in lines.iter().enumerate() {
                println!("{}: {}", i + 1, line);
                //board.
                if b == 1 {
                    //println!("{}", line);
                    let s = line.as_str();
                    data.push(s);
                }
                b = b ^ 1;
            }

            let mut num = 0;
            for d in data {
                //let temp_data = data[0];
                let temp_data = d;
                //let bt = sfen::to_board("4k4/9/9/9/9/9/P1P1P1P1P/9/4K4 b P 1", &am, &cm, &ph);
                let mut bt = sfen::to_board(temp_data, &am, &cm, &ph);
                bt.color = bt.root_color;
                //let moves: [u32; 700] = [0;700];
                //let moves = genmoves::gen_check(&mut bt, &am);
                let m = mate1ply::is_mate_in_1ply(&mut bt, &am, &pt);
                let mut s: String = move2csa(m);
                /*for m in moves {
                    s += &move2csa(m);
                    s += ",";
                    //println!("{}", s);
                }*/
                //break;

                if s == "4742NY" {
                    //println!("{}", s);
                    //println!("{}", s);
                }

                if s == "9191" {
                    println!("Generate No Mate Move.\n")
                }
                else {
                    println!("{}", s);
                }
                num += 1;
                if num == 384{
                    s += "";
                }
            }


        }
        Err(e) => eprintln!("ファイル読み込みエラー: {}", e),
    }
    //let x = cm.int_pc["k"];
    //let bt = sfen::to_board("4k4/9/9/9/9/9/P1P1P1P1P/9/4K4 b P 1", am, cm, ph);
    //let pc = bt.board[0];
}

pub fn test_mate(am: crate::attacks::Attacks, cm: crate::CommonMap, ph:[[[u128; SQUARENB]; PIECENB]; COLORNB]) {
    //let str_sfen = "6s2/6R2/6Bk1/6p2/7N1/9/9/9/4K4 b GN 1"; //P.9
    //let str_sfen = "6k2/5p1r1/5BN2/9/9/9/9/9/1K7 b BN 1"; //P.11
    //let str_sfen = "6skB/4g3l/8p/5p3/5N3/9/9/9/1K7 b GS 1"; //P.91
    //let str_sfen = "9/5gsk1/6n2/6R2/5B1Pp/9/9/9/1K7 b BG 1"; //P.93
    //let str_sfen = "4k4/9/9/9/1n7/2P6/1Kb6/2r6/2S6 w gn 1";
    //let str_sfen = "4k4/9/9/9/9/9/2nb5/1R1P5/2K6 w bn 1";
    //let str_sfen = "4k4/9/9/9/3n5/3P5/P8/L3G4/bKS6 w gs 1";
    /*let str_sfen = "4k4/9/9/9/Pp1b5/2r6/2N6/1KSG5/9 w bg 1";
    let mut move_cur: [u32; PLYMAX + 1] = [0;PLYMAX+1];
    let mut first_move = 0;
    let mut second_move = 0;
    let mut max_ply = 0;
    let mut is_abort = false;
    let mut is_mate_root = false;
    let mut bt = sfen::to_board(str_sfen, &am, &cm, &ph);
    let mut root_str_pv = "".to_string();
    let mut mate_proc: Vec<Vec<u32>> = vec![];
    let mut no_mate_proc: Vec<Vec<u32>> = vec![];
    let mut root_check_moves: Vec<u32> = vec![];
    let (s0:Sender<String>, r0:Receiver<String>) = std::sync::mpsc::channel();
    let mut mst: MateSearchTree = mate::MateSearchTree{move_cur: move_cur, mate_proc:mate_proc, no_mate_proc:no_mate_proc, first_move:first_move, 
        second_move:second_move, max_ply:max_ply, is_abort:is_abort, is_mate_root:is_mate_root, bt:bt, root_check_moves:root_check_moves, root_str_pv:root_str_pv, s0};
    let depth_max = 7;
    mst.mate_search_wrapper(depth_max, &am, &ph, cm);*/
}

pub fn test_repetition(am: crate::attacks::Attacks, cm: crate::CommonMap, ph:[[[u128; SQUARENB]; PIECENB]; COLORNB]) {
    let mut occ: [u128; 2] = [0, 0];
    let mut pc: [[u128; 16]; 2] = [[0;16],[0;16]];
    let mut pc: [[u128; 16]; 2] = [[0;16],[0;16]];
    let mut ha: [u32; COLORNB] = [0, 0];
    let mut sq_k: [u8; COLORNB] = [76, 4];
    let mut bt_a: [i8; SQUARENB] = [0;81];
    let mut r_c: u8 = 0;
    let mut rmoves:Vec<u32> = vec![];
    let mut prev_h: u128 = 0;
    let mut cur_h: u128 = 0;
    let mut h_ar: [u128; PLYMAX] = [0; PLYMAX];
    let mut temp_ply: u16 = 0;
    let mut bt: Board = Board{bb_occupied: occ, bb_piece: pc, hand: ha, sq_king: sq_k, board: bt_a, color: r_c, root_color: r_c, root_moves: rmoves, prev_hash: prev_h, current_hash: cur_h, hash_array: h_ar, ply: temp_ply};
    bt.init(&am, &ph);
    let mut s = "D,55,7776FU,3334FU,2726FU,8384FU,2625FU,8485FU,6978KI,4132KI,2524FU,2324FU,2824HI,8586FU,8786FU,8286HI,2434HI,2233KA,3436HI,8684HI,3626HI,3122GI,0087FU,5162OU,3938GI,3388UM,7988GI,8454HI,5958OU,0035KA,2656HI,5456HI,5756FU,3544KA,3736FU,0028FU,2937KE,2829TO,3829GI,0027HI,2938GI,2728RY,0029HI,2829RY,3829GI,0027HI,2938GI,2728RY,0029HI,2829RY,3829GI,0027HI,2938GI,2728RY,0029HI,2829RY,3829GI";
    //let ss = s.split(',');
    //let l = ss.count();
    let mut i = 0;
    let mut t: TT = tt::TT::new();
    for v in s.split(','){
        let x = v;
        if i == 0 || i == 1 {
            i += 1;
            continue;
        }
        println!("{}", x);
        let m = csa2move(&bt, x, &cm);
        t.store(bt.current_hash, 0.0, 0, false, 0, 0);
        bt.do_move(m, &am, &ph);
        i += 1;
    }
    let iret = bt.is_repetition(&t);
    println!("{}", iret);
}

pub fn test_declaration_win(am: crate::attacks::Attacks, cm: crate::CommonMap, ph:[[[u128; SQUARENB]; PIECENB]; COLORNB]) {
    //let s = "+L+NSGKGS+N+L/1+R5+B1/+P+P+P+P+P+P+P+P+P/9/9/9/+p+p+p+p+p+p+p+p+p/1+r5+b1/+l+nsgkgs+n+l b - 1";// 後手勝ち
    //let s = "+L+NSGKGS+N+L/+P+R5+B1/+P+P+P+P+P+P+P+P+P/9/9/9/+p+p+p+p+p+p+p+p1/1+r5+b1/+l+nsgkgs+n+l b - 1";// 先手勝ち
    //let s = "lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1";// どちらの勝ちでもない → 初期局面
    //let s = "+L+NSGK4/1+R7/+P+P+P+P+P4/9/9/9/+p+p+p+p+p4/7+b1/+l+nsgk4 b BGSNL4Prgsnl4p 1";// 後手勝ち
    //let s = "+L+NSGK4/1+R7/+P+P+P+P+P4/9/9/9/+p+p+p+p+p4/7+b1/+l+nsgk4 b BGSNL5Prgsnl3p 1";// 先手勝ち
    //let s = "4k4/9/9/9/9/9/9/4p4/4K4 b RB2G2S2N2L9Prb2g2s2n2l8p 1";// どちらの勝ちでもない → 先手玉が王手
    //let s = "4k4/4P4/9/9/9/9/9/9/4K4 b RB2G2S2N2L8Prb2g2s2n2l9p 1";// どちらの勝ちでもない → 後手玉が王手
    //let s = "+L+NSGKGS+N+L/1+R5+B1/+P+P+P+P+P+P+P+P+P/9/9/8k/+p+p+p+p+p+p+p+p+p/1+r5+b1/+l+nsg1gs+n+l b - 1";// どちらの勝ちでもない → 後手玉が宣言勝ちの位置にいない
    //let s = "+L+NSG1GS+N+L/+P+R5+B1/+P+P+P+P+P+P+P+P+P/K8/9/9/+p+p+p+p+p+p+p+p1/1+r5+b1/+l+nsgkgs+n+l b - 1";// どちらの勝ちでもない → 先手玉が宣言勝ちの位置にいない
    //let s = "+L+NSGK4/1+R7/+P+P+P+P+P4/9/9/8k/+p+p+p+p+p4/7+b1/+l+nsg5 b BGSNL4Prgsnl4p 1";// どちらの勝ちでもない → 後手玉が宣言勝ちの位置にいない
    let s = "+L+NSG5/1+R7/+P+P+P+P+P4/K8/9/9/+p+p+p+p+p4/7+b1/+l+nsgk4 b BGSNL5Prgsnl3p 1";// どちらの勝ちでもない → 先手玉が宣言勝ちの位置にいない
    let mut bt = sfen::to_board(s, &am, &cm, &ph);
    let result = bt.is_declaration_win();
    if result == 1 {
        println!("Black Win.");
    } else if result == 2 {
        println!("White Win.");
    }
    else {
        println!("You cannot declare.");
    }
}