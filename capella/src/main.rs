mod foo;
mod analyze;
mod color;
mod piece;
mod inout;
mod record;
mod bitboard;
mod board;
mod common;
mod map;
mod attacks;
mod hash;
mod csa;
mod r#move;
mod tt;
mod atkop;
mod direction;
mod sort;
mod genmoves;
mod mate1ply;
mod piecetable;
mod mate;
use burn::tensor::Device;
use burn_backend::cast::ToElement;
//mod model;
mod test0;
mod test1;
mod test2;
mod data;
mod sfen;
mod class;
mod feature;
mod node;
mod mcts;
mod env;
use std::io::prelude::*;
use std::fs::File;
use std::{str, vec};
use std::io::Error;
use std::collections::BTreeMap;
//use std::env as env2;
use crate::attacks::Attacks;
use crate::map::CommonMap;
use crate::board::Board;
use crate::piecetable::pt_init;
use crate::record::Record;

//use std::io;
fn main() {
    //const STACK_SIZE: usize = 512 * 1024 * 1024;
    const STACK_SIZE: usize = 512*512*64;
    const foo2: [u128; 8] = [0,1,2,3,4,5,6,7];
    foo2[0] = 9;
    std::thread::Builder::new()
        .stack_size(STACK_SIZE)
        .spawn(main_child)
        .unwrap()
        .join();
}

fn main_child() {

    let i = 1;
    let j = foo::add(i);
    let c = color::BLACK;
    //let r = inout::read_record_file();
    //let vec = vec![record::Record::new(); n]; 
    //let mut a:mut[Record; 30000] = [record::Record::new(); 30000];
    let vec_str: Vec<String> = Vec::new();
    //let r2: Result<(), Error> = data::Data::read_record_file("files/records0.txt", vec_str);
    println!("{}", "after the funeral.");
    let bb = bitboard::init();
    let mut b: bool = true;
    b = !b;
    let mut am: [u128; common::SQUARENB] = [0; 81];
    //let mut apa:[[u128; 16]; 2] = [[0;16], [0; 16]];
    let mut apa: [[[u128; 81]; 16]; 2] = [[[0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81]], [[0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81]]];
    let mut arm: [u128; common::SQUARENB] = [0; 81];
    let mut afm: [u128; common::SQUARENB] = [0; 81];
    let mut ad1m: [u128; common::SQUARENB] = [0; 81];
    let mut ad2m: [u128; common::SQUARENB] = [0; 81];
    let mut acm: [u128; common::SQUARENB] = [0; 81];
    let mut adm: [u128; common::SQUARENB] = [0; 81];
    let mut alm: [[u128; common::SQUARENB]; 2] = [[0; 81], [0; 81]];
    let mut aob: [[u128; common::SQUARENB]; common::SQUARENB] = [[0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81],
                                                         [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81],
                                                         [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81],
                                                         [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81],
                                                         [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81],
                                                         [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81],
                                                         [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81],
                                                         [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81],
                                                         [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81], [0; 81],
                                                         ];
    //let mut ara: <BTreeMap<u128, u128> as Example>::new;
    //let mut ara = BTreeMap::<u128,u128>::new();
    //let mut ara = BTreeMap::new();
    let mut ara:[BTreeMap<u128, u128>; common::SQUARENB] = [BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new()
                                                           ];
    let mut afa:[BTreeMap<u128, u128>; common::SQUARENB] = [BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new()
                                                           ];
    let mut ad1a:[BTreeMap<u128, u128>; common::SQUARENB] = [BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new()
                                                           ];
    let mut ad2a:[BTreeMap<u128, u128>; common::SQUARENB] = [BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new()
                                                           ];
    let mut aca:[BTreeMap<u128, u128>; common::SQUARENB] = [BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new()
                                                           ];

    let mut ada:[BTreeMap<u128, u128>; common::SQUARENB] = [BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
                                                            BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new()
                                                           ];

    let mut ala:[[BTreeMap<u128, u128>; common::SQUARENB]; common::COLORNB] = [[BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(), BTreeMap::<u128,u128>::new(),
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


    let mut at: Attacks = attacks::Attacks{abb_mask: am, abb_piece_attacks: apa, abb_rank_mask: arm, abb_file_mask: afm, abb_diag1_mask: ad1m, abb_diag2_mask: ad2m, abb_rank_attacks: ara, abb_file_attacks: afa, abb_diag1_attacks: ad1a, abb_diag2_attacks: ad2a, abb_cross_mask: acm, abb_diagonal_mask: adm, abb_cross_attacks: aca, abb_diagonal_attacks: ada, abb_lance_mask: alm, abb_lance_attacks: ala, abb_obstacles: aob};
    at.init();
    let mut btm0: BTreeMap<&str, u8> = BTreeMap::new();
    let mut btm1: BTreeMap<&str, u8> = BTreeMap::new();
    let mut btm2: BTreeMap<&str, u8> = BTreeMap::new();
    //let mut cm: CommonMap = map::CommonMap{csa_to_sq: btm0, usi_to_sq: btm1, spc_to_ipc: btm2};
    let mut cm: CommonMap = map::CommonMap::new();
    let mut rndt: [[[u128; common::SQUARENB]; common::PIECENB]; common::COLORNB] = hash::ini_random_table();
    let mut occ: [u128; 2] = [0, 0];
    let mut pc: [[u128; 16]; 2] = [[0;16],[0;16]];
    let mut ha: [u32; common::COLORNB] = [0, 0];
    let mut sq_k: [u8; common::COLORNB] = [76, 4];
    let mut bt_a: [i8; common::SQUARENB] = [0;81];
    let mut r_c: u8 = 0;
    let mut rmoves: Vec<u32> = vec![];
    let mut prev_h: u128 = 0;
    let mut cur_h: u128 = 0;
    let mut h_ar: [u128; common::PLYMAX] = [0; common::PLYMAX];
    let mut temp_ply: u16 = 0;
    let mut bt: Board = board::Board{bb_occupied: occ, bb_piece: pc, hand: ha, sq_king: sq_k, board: bt_a, color: r_c, root_color: r_c, root_moves: rmoves, prev_hash: prev_h, current_hash: cur_h, hash_array: h_ar, ply: temp_ply};
    let n = 8i128;
    let nn = n.trailing_zeros();
    let n2 = 32i128;
    let nn2 = n2.trailing_zeros();
    let nn3 = n.leading_zeros();
    let tekito = 80-nn;
    let pt = pt_init();
    //bt.init(at, rndt);
    //println!("{}", nn);
    //println!("{}", nn2);
    //println!("{}", nn3);
    //println!("{}", tekito);
    //assert_eq!(n.trailing_ones(), 2);
    //let lines = io::stdin().lines();
    //for line in lines {
    //    println!("got a line: {}", line.unwrap());
    //}
    //let s = "7776FU";
    //let aaaa = &s[0..1];
    //let bbb = cm.csa_to_sq;
    //println!("{:?}", cm.csa_to_sq.keys());
    //let ifrom = cm.csa_to_sq[&s[0..2]];
    //let m = csa::csa2move(bt, s, cm);
    //println!("{}", nn);
    //println!("{}", nn3);
    //let res2 = test0::read_test_file("files/test_data_drop.txt");
    //let res = test0::test_func();
    //test0::test_drop(at, cm, rndt);
    //test0::test_evasion(at, cm, rndt);
    //test0::test_check(at, cm, rndt);
    //test0::test_mate1ply(at, cm, rndt, pt);
    //test0::test_mate(at, cm, rndt);
    //test0::test_repetition(at, cm, rndt);
    //test0::test_declaration_win(at, cm, rndt);
    //test1::test1();
    //test1::train_policy();
    
    //test1::train_child(&at, &cm, &rndt);
    //test1::predict(&at, &cm, &rndt);
    //test1::train_child2(&at, &cm, &rndt);
    //test1::train_child3(&at, &cm, &rndt);
    //test2::test_parent();
    let mut vec = "1716FU";
    let m = csa::csa2move(&bt, vec, &cm);

    
    /*let mut n = 11;
    let mut m = n / 2;
    let mut l = n / 2;
    if n != (m * 2) {
        m += 1;
    }
    println!("{} {} {}", n, m, l);*/
    /*let bunbo = 119;
    let bunsi = 60;
    let bunsi = bunsi.to_f32();
    let v = bunsi;
    let v = v * 100.0;
    let v = (v / bunbo.to_f32()) * 100.0;
    let v = v.round() / 100.0;*/
    //let v = v.round();
    //println!("{}", v);
    //println!("%");
    analyze::analyze(&at, &cm, &rndt, &pt, 1);

    //println!("baka\n")
    //println!("{}", &s[0..2]);
    //println!("Hello, world!");
    //println!("{}", j);
    //println!("{}", bbb);
}
