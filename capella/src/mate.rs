use core::num;
use std::println;
use std::vec;
use std::sync::mpsc;
use std::thread::yield_now;
use std::time::Instant;

//use crate::board;
use crate::attacks::Attacks;
use crate::board::Board;
use crate::common::PLYMAX;
use crate::common::MOVESMAX;
use crate::common::SQUARENB;
use crate::common::PIECENB;
use crate::common::COLORNB;
use crate::CommonMap;
use crate::piece::EMPTY;
use crate::piece::KING;
use crate::genmoves::gen_evasion;
use crate::genmoves::gen_check;
use crate::attacks;
use crate::r#move::cap_piece;
use crate::r#move::piece_type;
use crate::atkop::is_attacked;
use crate::csa::move2csa;
use crate::sfen::to_board;

pub struct MateSearchTree {
    pub move_cur: [u32; PLYMAX + 1],
    pub mate_proc: Vec<Vec<u32>>,
    pub no_mate_proc: Vec<Vec<u32>>,
    pub first_move: u32,
    pub second_move: u32,
    pub max_ply: u16,
    pub is_abort: bool,
    pub is_mate_root: bool,
    pub bt: Board,
    pub root_check_moves: Vec<u32>,
    pub root_str_pv: String,
    pub search_time_limit: u32,
    pub time_buffer: u32,
    pub sw: Instant,
    pub queue_to_main_thread: mpsc::Sender<String>,// mainに投げる
    pub task_number: u8,
}

impl MateSearchTree<> {
    pub fn new(str_sfen:String, am: &Attacks, cm: &CommonMap, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB], stl:u32, s: mpsc::Sender<String>, tn: u8) -> Self {
        Self {
            move_cur: [0;PLYMAX+1],
            first_move: 0,
            second_move: 0,
            max_ply: 0,
            is_abort: false,
            is_mate_root: false, 
            bt: to_board(&str_sfen, am, cm, ph),
            root_str_pv: "".to_string(),
            mate_proc: vec![],
            no_mate_proc: vec![],
            root_check_moves: vec![],
            search_time_limit: stl,
            time_buffer: 300,
            sw: Instant::now(),
            queue_to_main_thread: s,
            task_number: tn
        }
    }
    // マルチタスクの時はrootの王手をタスク数で分割する。
    pub fn gen_root_check_moves(&mut self, am: &attacks::Attacks, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB]) {
        let moves: Vec<u32> = gen_check(&mut self.bt, am);
        let limit = moves.len();
        for i in 0..limit {
            self.root_check_moves.push(moves[i]);
        }
    }

    pub fn set_root_check_moves(&mut self, check_moves: Vec<u32>) {
        let limit = check_moves.len();
        for i in 0..limit {
            self.root_check_moves.push(check_moves[i]);
        }
    }

    pub fn mate_search_wrapper(&mut self, depth_max: u16, am: &attacks::Attacks, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB], cm: crate::CommonMap) {
        let mut rest_depth :u16 = 1;
        while rest_depth <= depth_max {
            self.max_ply = rest_depth;
            for i in 0..PLYMAX {
                self.move_cur[i] = 0;
            }
            self.mate_proc.clear();
            self.no_mate_proc.clear();
            self.first_move = 0;
            self.second_move = 0;
            self.root_check_moves = vec![];

            self.is_mate_root = self.offend(rest_depth, 1, am, ph);

            if self.is_mate_root == true {
                break;
            }

            if self.is_abort == true {
                self.is_mate_root = false;
                break;
            }

            rest_depth += 2;
        }
        // このあたりでmain threadにself.root_str_pvを返す。
        if self.is_mate_root == true && self.is_abort == false {
            self.root_str_pv = self.out_result(rest_depth, cm);
            self.queue_to_main_thread.send(self.root_str_pv.clone());
            println!("mate detected!");
            println!("{}", self.root_str_pv); 
        }
        else {
            let s:String = String::new();
            self.queue_to_main_thread.send(s);
            println!("mate search did not detect mate.");
        }
    }
    pub fn out_result(&mut self, rest_depth: u16, cm: crate::CommonMap) ->String {
        let mut str_pv = String::from("");
        let l = &self.mate_proc;
        let nl = &self.no_mate_proc;
        let str_color = ["+", "-"];
        let str_spc: &str = ",";
        let mut b = false;
        let mut idxes: Vec<u32> = vec![];
        let limit = l.len() as i32;
        for i in 0..limit {
            let mut s = (i+1).to_string() + "/" + &limit.to_string();
            println!("{}", s);
            //println!("{}", i);
            let limit2 = nl.len() as i32;
            for j in 0..limit2 {
                let limit3 = nl[j as usize].len() as i32;
                b = false;
                for k in 0..limit3 {
                    if l[i as usize][k as usize] != nl[j as usize][k as usize] {
                        b = true;
                        break;
                    }
                }
                if b == false {
                    idxes.push(i as u32);
                }
            }
        }
        for i in 0..limit {
            if idxes.contains(&(i as u32)) {
                continue;
            }
            //println!("{}", m);
            str_pv = String::from("");
            let mut temp_color = self.bt.root_color as usize;
            let limit2 = rest_depth;
            for j in 0..limit2 {
                str_pv += str_color[temp_color];
                str_pv += &move2csa(l[i as usize][j as usize]);
                if j != (limit2 - 1) {
                    str_pv += str_spc;
                }
                temp_color ^= 1;
            }
            println!("{}", str_pv);
        }
        return str_pv.to_string();
    }
    pub fn offend(&mut self, rest_depth: u16, ply: u16, am: &attacks::Attacks, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB]) ->bool {
        let mut check_moves: Vec<u32> = vec![];
        let mut moves = vec![];
        let self_color = self.bt.color;
        let opponent_color = self.bt.color ^ 1;
        let sq_king = self.bt.sq_king[self.bt.color as usize] as i8;
        let sq_opponent_king = self.bt.sq_king[opponent_color as usize] as i8;
        let mut is_mate = false;
        let duration = self.sw.elapsed().as_millis() as u32;
        if self.search_time_limit < (duration + self.time_buffer) {
            self.is_abort = true;
            return false;
        }
        if self.is_abort == true {
            return false;
        }
        // generate check moves.
        if ply != 1 {
            moves = gen_check(&mut self.bt, &am);
            let limit = moves.len();
            for i in 0..limit {
                check_moves.push(moves[i]);
            }
        }
        else {
            self.gen_root_check_moves(&am, &ph);
            let mut num_moves = self.root_check_moves.len();
            let m = num_moves / 2;
            let mut limit = m;
            if self.task_number == 0 {
                if num_moves != (m * 2) {
                    limit += 1;
                }
            }
            if self.task_number == 0 {
                for i in 0..limit {
                    check_moves.push(self.root_check_moves[i]);
                }
            }
            else {
                let mut counter = 0;
                let mut index = num_moves - 1;
                while counter < limit {
                    check_moves.push(self.root_check_moves[index]);
                    index -= 1;
                    counter += 1;
                }
                
            }
            //let limit = self.root_check_moves.len();
            //println!("check_moves_num={}", limit);
            /*for i in 0..limit {
                check_moves.push(self.root_check_moves[i]);
            }*/
        }
        // It is not mate, if check moves is not generated.
        if check_moves.len() as u16 == 0 {
            return false;
        }
        let limit2 = check_moves.len();
        for i in 0..limit2 {
            if self.is_abort == true {
                return false;
            }
            self.move_cur[ply as usize] = check_moves[i as usize];
            if cap_piece(self.move_cur[ply as usize]) == KING as u32 {
                continue;
            }
            if piece_type(self.move_cur[ply as usize]) == EMPTY as u32 {
                continue;
            }
            //println!("bb_occupied_before{}", self.bt.bb_occupied[self_color as usize]);
            //println!("bb_occupied_opponent_before{}", self.bt.bb_occupied[opponent_color as usize]);
            Board::do_move(&mut self.bt, self.move_cur[ply as usize], am, ph);
            //println!("bb_occupied_after{}", self.bt.bb_occupied[self_color as usize]);
            //println!("bb_occupied_opponent_after{}", self.bt.bb_occupied[opponent_color as usize]);
            if is_attacked(&mut self.bt, sq_opponent_king, opponent_color as i8, am) == 0 {
                Board::undo_move(&mut self.bt, self.move_cur[ply as usize], am);
                continue;
            }
            let atk = is_attacked(&mut self.bt, sq_king, self_color as i8, am);
            //println!("atk={}", atk);

            if is_attacked(&mut self.bt, sq_king, self_color as i8, am) != 0 {
                Board::undo_move(&mut self.bt, self.move_cur[ply as usize], am);
                continue;
            }

            /*println!("ply=");
            println!("{}", ply);*/
            /*let aaaaaaaa = move2csa(self.move_cur[ply as usize]);
            if ply == 1 {
                println!("{}", aaaaaaaa);
            }*/

            /*if rest_depth == 3 && aaaaaaaa == "7888RY" {
                let aaaaaa = 0;
            }

            if rest_depth == 3 && ply == 1{
                let aaa = 0;
            }*/

            is_mate = self.defend(rest_depth - 1, ply + 1, am, ph);

            //let aaaaaaaaaaaaa = self.bt.board[15];
            //let aaaaaaaaaaaab = self.bt.board[25];
            //println!("{}", self.bt.board[15]);
            //println!("{}", self.bt.board[25]);

            //if rest_depth == 3 && ply == 1{
            //    let aaa = 0;
            //}

            if is_mate == true {
                if ply == self.max_ply {
                    let mut moves2: Vec<u32> = vec![];
                    for j in 1..ply + 1 {
                        moves2.push(self.move_cur[j as usize]);
                    }
                    self.mate_proc.push(moves2);
                }
                Board::undo_move(&mut self.bt, self.move_cur[ply as usize], am);
                return true;
            }
            Board::undo_move(&mut self.bt, self.move_cur[ply as usize], am);
        }
        return false;
    }
    pub fn defend(&mut self, rest_depth: u16, ply: u16, am: &attacks::Attacks, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB]) ->bool {
        //let mut evasion_moves: Vec<u32> = vec![];
        let self_color = self.bt.color;
        //let sq_king = self.bt.sq_king[self.bt.color as usize] as i8;
        let mut is_mate = false;
        let mut mate_count = 0;
        let duration = self.sw.elapsed().as_millis() as u32;
        if self.search_time_limit < (duration + self.time_buffer) {
            self.is_abort = true;
            return false;
        }
        if self.is_abort == true {
            return false;
        }
        // generate evasion moves.
        let evasion_moves: Vec<u32> = gen_evasion(&mut self.bt, am, ph);

        // If rest depth equals to 0 and evasion moves generated, it's not mate.
        if rest_depth == 0 && evasion_moves.iter().count() != 0 {
            return false;
        }

        // If no evasion moves generated, it is mate.
        if evasion_moves.iter().count() == 0 {
            return true;
        }
        //println!("evasion_count={}", evasion_moves.iter().count());
        for i in 0..evasion_moves.iter().count() {// count - 1かもしれない。
            if self.is_abort == true {
                return false;
            }
            self.move_cur[ply as usize] = evasion_moves[i as usize];
            Board::do_move(&mut self.bt, self.move_cur[ply as usize], am, ph);
            let sq_king = self.bt.sq_king[self_color as usize] as i8;
            if is_attacked(&mut self.bt, sq_king, self_color as i8, am) != 0 {
                Board::undo_move(&mut self.bt, self.move_cur[ply as usize], am);
                continue;
            }
            //println!("ply=");
            //println!("{}", ply);
            /*let aaaaaaaa = move2csa(self.move_cur[ply as usize]);
            if ply == 2 {
                println!("{}", aaaaaaaa);
            }*/
            //println!("{}", self.bt.board[15]);
            //println!("{}", self.bt.board[25]);
            is_mate = self.offend(rest_depth - 1, ply + 1, am, ph);
            if is_mate == false {
                let mut moves2: Vec<u32> = vec![];
                for j in 0..ply-1 {
                    let idx = j + 1;
                    moves2.push(self.move_cur[idx as usize]);
                }
                if moves2.len() != 0 {
                    self.no_mate_proc.push(moves2);
                }
                Board::undo_move(&mut self.bt, self.move_cur[ply as usize], am);
                return false;
            }
            else {
                mate_count += 1;
            }
            Board::undo_move(&mut self.bt, self.move_cur[ply as usize], am);
        }
        if ply == 2 && mate_count == evasion_moves.iter().count() {
            self.first_move = self.move_cur[1];
            self.second_move = self.move_cur[2];
        }
        return true;
    }
}
