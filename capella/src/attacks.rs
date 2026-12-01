use std::io::prelude::*;
use std::fs::File;
use std::str;
use std::collections::BTreeMap;
use crate::common::SQUARENB;
use crate::common::COLORNB;
use crate::common::PIECENB;
use crate::common::BBFILE;
use crate::color::BLACK;
use crate::color::WHITE;
use crate::piece::PAWN;
use crate::piece::KNIGHT;
use crate::piece::SILVER;
use crate::piece::GOLD;
use crate::piece::PRO_PAWN;
use crate::piece::PRO_LANCE;
use crate::piece::PRO_KNIGHT;
use crate::piece::PRO_SILVER;
use crate::piece::KING;
pub struct Attacks {
    pub abb_mask: [u128; SQUARENB],
    //pub abb_piece_attacks :[[u128; SQUARENB]; PIECENB],
    pub abb_piece_attacks :[[[u128; SQUARENB]; PIECENB]; COLORNB],
    pub abb_rank_mask :[u128; SQUARENB],
    pub abb_file_mask :[u128; SQUARENB],
    pub abb_diag1_mask :[u128; SQUARENB],
    pub abb_diag2_mask :[u128; SQUARENB],
    pub abb_rank_attacks :[BTreeMap<u128, u128>; SQUARENB],
    pub abb_file_attacks :[BTreeMap<u128, u128>; SQUARENB],
    pub abb_diag1_attacks :[BTreeMap<u128, u128>; SQUARENB],
    pub abb_diag2_attacks :[BTreeMap<u128, u128>; SQUARENB],
    pub abb_cross_mask :[u128; SQUARENB],
    pub abb_diagonal_mask :[u128; SQUARENB],
    pub abb_cross_attacks :[BTreeMap<u128, u128>; SQUARENB],
    pub abb_diagonal_attacks :[BTreeMap<u128, u128>; SQUARENB],
    pub abb_lance_mask :[[u128; SQUARENB]; COLORNB],
    pub abb_lance_attacks :[[BTreeMap<u128, u128>; SQUARENB]; COLORNB],
    pub abb_obstacles :[[u128; SQUARENB]; SQUARENB],
}

impl Attacks<>{
    pub fn abb_mask_init(a:&mut[u128; SQUARENB], file_name: &str) -> std::io::Result<()> {
        let mut f = File::open(file_name)?;
        let mut buffer = String::new();
        f.read_to_string(&mut buffer);
        let mut lines = buffer.lines();
        let mut i: usize = 0;
        while let Some(line) = lines.next() {
            let v: Vec<&str> = line.split(',').collect();
            a[i] = v[1].parse().unwrap();
            //println!("{}", a[i]);
            i += 1;
        }
        Ok(())
    }
    pub fn abb_lance_mask_init(a:&mut[[u128; SQUARENB]; COLORNB], file_name: &str) -> std::io::Result<()> {
        let mut f = File::open(file_name)?;
        let mut buffer = String::new();
        f.read_to_string(&mut buffer);
        let mut lines = buffer.lines();
        while let Some(line) = lines.next() {
            let v: Vec<&str> = line.split(',').collect();
            let mut c: usize = v[0].parse().unwrap();
            let mut sq: usize = v[1].parse().unwrap();
            c -= 1;
            sq -= 1;
            a[c][sq] = v[2].parse().unwrap();
            //println!("{}", a[i]);
        }
        Ok(())
    }
    pub fn abb_attacks_init(a:&mut[BTreeMap<u128,u128>; SQUARENB], file_name: &str) -> std::io::Result<()> {
        let mut f = File::open(file_name)?;
        let mut buffer = String::new();
        f.read_to_string(&mut buffer);
        let mut lines = buffer.lines();
        let mut i: usize = 0;
        while let Some(line) = lines.next() {
            let v: Vec<&str> = line.split(',').collect();
            let mut index: usize = v[0].parse().unwrap();
            index -= 1;
            let k: u128 = v[1].parse().unwrap();
            let v: u128 = v[2].parse().unwrap();
            //a[i] = v[1].parse().unwrap();
            a[index].insert(k, v);
            //a[1].insert(8,8);
            //println!("{}", a[0]);
            i += 1;
        }
        Ok(())
    }
    pub fn abb_lance_attacks_init(a:&mut[[BTreeMap<u128,u128>; SQUARENB]; COLORNB], file_name: &str) -> std::io::Result<()> {
        let mut f = File::open(file_name)?;
        let mut buffer = String::new();
        f.read_to_string(&mut buffer);
        let mut lines = buffer.lines();
        let mut i: usize = 0;
        while let Some(line) = lines.next() {
            let v: Vec<&str> = line.split(',').collect();
            let mut c: usize = v[0].parse().unwrap();
            c -= 1;
            let mut index: usize = v[1].parse().unwrap();
            index -= 1;
            let k: u128 = v[2].parse().unwrap();
            let v: u128 = v[3].parse().unwrap();
            //a[i] = v[1].parse().unwrap();
            a[c][index].insert(k, v);
            //a[1].insert(8,8);
            //println!("{}", a[0]);
            i += 1;
        }
        Ok(())
    }
    pub fn abb_obstacles_init(a:&mut[[u128; SQUARENB]; SQUARENB], file_name: &str) -> std::io::Result<()> {
        let mut f = File::open(file_name)?;
        let mut buffer = String::new();
        f.read_to_string(&mut buffer);
        let mut lines = buffer.lines();
        while let Some(line) = lines.next() {
            let v: Vec<&str> = line.split(',').collect();
            let mut from: usize = v[0].parse().unwrap();
            let mut to: usize = v[1].parse().unwrap();
            from -= 1;
            to -= 1;
            a[from][to] = v[2].parse().unwrap();
            //println!("{}", a[i]);
        }
        Ok(())
    }
    pub fn init(&mut self){
        Self::abb_mask_init(&mut self.abb_rank_mask, "files/abb_rank_mask_ex.txt");
        Self::abb_mask_init(&mut self.abb_file_mask, "files/abb_file_mask_ex.txt");
        Self::abb_mask_init(&mut self.abb_diag1_mask, "files/abb_diag1_mask_ex.txt");
        Self::abb_mask_init(&mut self.abb_diag2_mask, "files/abb_diag2_mask_ex.txt");
        Self::abb_mask_init(&mut self.abb_diagonal_mask, "files/abb_diagonal_mask_ex.txt");
        Self::abb_mask_init(&mut self.abb_cross_mask, "files/abb_cross_mask_ex.txt");
        Self::abb_attacks_init(&mut self.abb_rank_attacks, "files/abb_rank_attacks.txt");
        Self::abb_attacks_init(&mut self.abb_file_attacks, "files/abb_file_attacks.txt");
        Self::abb_attacks_init(&mut self.abb_diag1_attacks, "files/abb_diag1_attacks.txt");
        Self::abb_attacks_init(&mut self.abb_diag2_attacks, "files/abb_diag2_attacks.txt");
        Self::abb_attacks_init(&mut self.abb_cross_attacks, "files/abb_cross_attacks.txt");
        Self::abb_attacks_init(&mut self.abb_diagonal_attacks, "files/abb_diagonal_attacks.txt");
        Self::abb_lance_mask_init(&mut self.abb_lance_mask, "files/abb_lance_mask_ex.txt");
        Self::abb_lance_attacks_init(&mut self.abb_lance_attacks, "files/abb_lance_attacks.txt");
        Self::abb_obstacles_init(&mut self.abb_obstacles, "files/abb_obstacles.txt");
        for i in 0..SQUARENB {
            self.abb_mask[i] = 1 << (SQUARENB - i - 1);
        }

        for c in 0..COLORNB {
            for pc in 1..PIECENB {
                for i in 0..SQUARENB {                    
                    if c == BLACK as usize {
                        if pc == PAWN as usize {
                            if i > 8 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 9];
                                //println!("{}", self.abb_piece_attacks[c][pc][i]);
                            }
                        }
                        else if pc == SILVER as usize {
                            if i == 0 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i + 10];
                            }
                            else if i == 8 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i + 8];
                            }
                            else if i == 72 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 8] | self.abb_mask[i - 9];
                            }
                            else if i == 80 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 9] | self.abb_mask[i - 10];
                            }
                            else if i >= 1 && i <= 7 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i + 8] | self.abb_mask[i + 10];
                            }
                            else if i >= 73 && i <= 79 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 8] | self.abb_mask[i - 9] | self.abb_mask[i - 10];
                            }
                            else if i != 0 && i != 72 && (self.abb_mask[i] & BBFILE[0]) != 0 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 9] | self.abb_mask[i - 8] | self.abb_mask[i + 10];
                            }
                            else if i != 8 && i != 80 && (self.abb_mask[i] & BBFILE[8]) != 0 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 10] | self.abb_mask[i - 9] | self.abb_mask[i + 8];
                            }
                            else {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 8] | self.abb_mask[i - 9] | self.abb_mask[i - 10] | self.abb_mask[i + 8] | self.abb_mask[i + 10];
                            }
                        }
                        else if pc == GOLD as usize || pc == PRO_PAWN as usize || pc == PRO_LANCE as usize || pc == PRO_KNIGHT as usize || pc == PRO_SILVER as usize {
                            if i == 0 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i + 1] | self.abb_mask[i + 9];
                            }
                            else if i == 8 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 1] | self.abb_mask[i + 9];
                            }
                            else if i == 72 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 8] | self.abb_mask[i - 9] | self.abb_mask[i + 1];
                            }
                            else if i == 80 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 9] | self.abb_mask[i - 10] | self.abb_mask[i - 1];
                            }
                            else if i >= 1 && i <= 7 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 1] | self.abb_mask[i + 1] | self.abb_mask[i + 9];
                            }
                            else if i >= 73 && i <= 79 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 1] | self.abb_mask[i - 8] | self.abb_mask[i - 9] | self.abb_mask[i - 10] | self.abb_mask[i + 1];
                            }
                            else if i != 0 && i != 72 && (self.abb_mask[i] & BBFILE[0]) != 0 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 9] | self.abb_mask[i - 8] | self.abb_mask[i + 1] | self.abb_mask[i + 9];
                            }
                            else if i != 8 && i != 80 && (self.abb_mask[i] & BBFILE[8]) != 0 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 1] | self.abb_mask[i - 9] | self.abb_mask[i - 8] | self.abb_mask[i + 9];
                            }
                            else {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 8] | self.abb_mask[i - 9] | self.abb_mask[i - 10] | self.abb_mask[i - 1] | self.abb_mask[i + 1] | self.abb_mask[i + 9];
                            }
                        }
                        else if pc == KNIGHT as usize {
                            if i >= 18 {
                                if self.abb_mask[i] & BBFILE[0] != 0 {
                                    self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 17];
                                }
                                else if self.abb_mask[i] & BBFILE[8] != 0 {
                                    self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 19];
                                }
                                else {
                                    self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 17] | self.abb_mask[i - 19];
                                }
                            }
                        }
                    }
                    else {
                        if pc == PAWN as usize {
                            if i < 72 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i + 9];
                                //println!("{}", self.abb_piece_attacks[c][pc][i]);
                            }
                        }
                        else if pc == SILVER as usize {
                            if i == 0{
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i + 9] | self.abb_mask[i + 10];
                            }
                            else if i == 8 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i + 8] | self.abb_mask[i + 9];
                            }
                            else if i == 72 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 8];
                            }
                            else if i == 80 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 10];
                            }
                            else if i >= 1 && i <= 7 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i + 8] | self.abb_mask[i + 9] | self.abb_mask[i + 10];
                            }
                            else if i >= 73 && i <= 79 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 8] | self.abb_mask[i - 10];
                            }
                            else if i != 0 && i != 72 && (self.abb_mask[i] & BBFILE[0]) != 0 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 8] | self.abb_mask[i + 9] | self.abb_mask[i + 10];
                            }
                            else if i != 8 && i != 80 && (self.abb_mask[i] & BBFILE[8]) != 0 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 10] | self.abb_mask[i + 8] | self.abb_mask[i + 9];
                            }
                            else {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 8] | self.abb_mask[i - 10] | self.abb_mask[i + 8] | self.abb_mask[i + 9] | self.abb_mask[i + 10];
                            }
                        }
                        else if pc == GOLD as usize || pc == PRO_PAWN as usize || pc == PRO_LANCE as usize || pc == PRO_KNIGHT as usize || pc == PRO_SILVER as usize {
                            if i == 0 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i + 1] | self.abb_mask[i + 9] | self.abb_mask[i + 10];
                            }
                            else if i == 8 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 1] | self.abb_mask[i + 9] | self.abb_mask[i + 8];
                            }
                            else if i == 72 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 9] | self.abb_mask[i + 1];
                            }
                            else if i == 80 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 9] | self.abb_mask[i - 1];
                            }
                            else if i >= 1 && i <= 7 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i + 8] | self.abb_mask[i + 9] | self.abb_mask[i + 10] | self.abb_mask[i - 1] | self.abb_mask[i + 1];
                            }
                            else if i >= 73 && i <= 79 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 1] |  self.abb_mask[i - 9] |  self.abb_mask[i + 1];
                            }
                            else if i != 0 && i != 72 && (self.abb_mask[i] & BBFILE[0]) != 0 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i + 9] | self.abb_mask[i + 10] | self.abb_mask[i + 1] | self.abb_mask[i - 9];
                            }
                            else if i != 8 && i != 80 && (self.abb_mask[i] & BBFILE[8]) != 0 {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 1] | self.abb_mask[i - 9] | self.abb_mask[i + 8] | self.abb_mask[i + 9];
                            }
                            else {
                                self.abb_piece_attacks[c][pc][i] = self.abb_mask[i + 8] | self.abb_mask[i + 9] | self.abb_mask[i + 10] | self.abb_mask[i - 1] | self.abb_mask[i + 1] | self.abb_mask[i - 9];
                            }
                        }
                        else if pc == KNIGHT as usize {
                            if i <= 62 {
                                if self.abb_mask[i] & BBFILE[0] != 0 {
                                    self.abb_piece_attacks[c][pc][i] = self.abb_mask[i + 19];
                                }
                                else if self.abb_mask[i] & BBFILE[8] != 0 {
                                    self.abb_piece_attacks[c][pc][i] = self.abb_mask[i + 17];
                                }
                                else {
                                    self.abb_piece_attacks[c][pc][i] = self.abb_mask[i + 17] | self.abb_mask[i + 19];
                                }
                            }
                        }
                    }
                    if pc == KING as usize {
                        if i == 0 {
                            self.abb_piece_attacks[c][pc][i] = self.abb_mask[i + 1] | self.abb_mask[i + 9] | self.abb_mask[i + 10];
                        }
                        else if i == 8 {
                            self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 1] | self.abb_mask[i + 9] | self.abb_mask[i + 8];
                        }
                        else if i == 72 {
                            self.abb_piece_attacks[c][pc][i] = self.abb_mask[i + 1] | self.abb_mask[i - 9] | self.abb_mask[i - 8];
                        }
                        else if i == 80 {
                            self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 1] | self.abb_mask[i - 9] | self.abb_mask[i - 10];
                        }
                        else if i >= 1 && i <= 7 {
                            self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 1] | self.abb_mask[i + 1] | self.abb_mask[i + 8] | self.abb_mask[i + 9] | self.abb_mask[i + 10];
                        }
                        else if i >= 73 && i <= 79 {
                            self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 1] | self.abb_mask[i + 1] | self.abb_mask[i - 8] | self.abb_mask[i - 9] | self.abb_mask[i - 10];
                        }
                        else if i != 0 && i != 72 && self.abb_mask[i] & BBFILE[0] != 0 {
                            self.abb_piece_attacks[c][pc][i] = self.abb_mask[i + 1] | self.abb_mask[i - 9] | self.abb_mask[i - 8] | self.abb_mask[i + 9] | self.abb_mask[i + 10];
                        }
                        else if i != 8 && i != 80 && self.abb_mask[i] & BBFILE[8] != 0 {
                            self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 1] | self.abb_mask[i - 9] | self.abb_mask[i - 10] | self.abb_mask[i + 8] | self.abb_mask[i + 9];
                        }
                        else {
                            self.abb_piece_attacks[c][pc][i] = self.abb_mask[i - 8] | self.abb_mask[i - 9] | self.abb_mask[i - 10] | self.abb_mask[i - 1] | self.abb_mask[i + 1] | self.abb_mask[i + 8] | self.abb_mask[i + 9] | self.abb_mask[i + 10];
                        }
                    }
                }
            }
        }
    }
}