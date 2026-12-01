use crate::atkop::{is_attacked, is_pinned_on_king};
use crate::attacks::Attacks;
use crate::bitboard::init;
use crate::board::{self, Board};
use crate::common::SQUARENB;
use crate::common::PIECENB;
use crate::common::COLORNB;
use crate::direction::ADIREC;
use crate::csa::{csa2move, move2csa};
use crate::genmoves::gen_nocap;
use crate::genmoves::gen_cap;
use crate::genmoves::gen_drop;
use crate::genmoves::gen_evasion;
use crate::map::CommonMap;
use crate::mate1ply::is_mate_in_1ply;
use crate::r#move::from;
use crate::r#move::to;
use crate::r#move::cap_piece;
use crate::node::{self, Node};
use crate::piece::KING;
use crate::sfen::{to_board, to_sfen};
use crate::tt::TT;
use crate::test1::is_move_valid;
use std::collections::BTreeMap;
use std::sync::mpsc;
use std::thread::yield_now;
use std::{thread, vec};
use std::time::{Duration, Instant};
use burn_backend::cast::ToElement;
use rand::prelude::*;

pub struct MCTS {
    pub bt: Board,
    pub node_list: Vec<Node>,
    pub playout_count: u32,
    pub root_output: Vec<f32>,
    pub value_lambda: f32,
    pub nthr: u32,
    pub task_number: u16,
    pub search_time_limit: u32,
    pub time_buffer: u32,
    pub sw: std::time::Instant,
    pub queue_from_main_thread_p: mpsc::Receiver<String>,// mainから受ける
    pub queue_to_main_thread_p: mpsc::Sender<String>,// mainに投げる
    pub queue_from_main_thread_v: mpsc::Receiver<String>,// mainから受ける
    pub queue_to_main_thread_v: mpsc::Sender<String>,// mainに投げる
    //pub queue_from_main_thread_r: mpsc::Receiver<Vec<Node>>,// mainから受ける
    //pub queue_to_main_thread_r: mpsc::Sender<Vec<Node>>,// mainに投げる
    //pub queue_from_main_thread_r: mpsc::Receiver<String>,// mainから受ける
    pub queue_to_main_thread_r: mpsc::Sender<String>,// mainに投げる
    pub queue_from_main_thread_a: mpsc::Receiver<String>,// mainから受ける
    pub tt1: TT,
    pub is_abort: bool,
    pub is_finished: bool,
}

impl MCTS {
    pub fn new(str_sfen: &str, am:&Attacks, cm: &CommonMap<'_>, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB], 
                r0: mpsc::Receiver<String>, s0: mpsc::Sender<String>, r1: mpsc::Receiver<String>, s1: mpsc::Sender<String>, 
                s2: mpsc::Sender<String>, r2: mpsc::Receiver<String>, tt0: TT)-> Self {
        Self {
            bt: to_board(str_sfen, am, cm, ph),
            node_list: vec![],
            playout_count: 0,
            root_output: vec![],
            value_lambda: 0.20,
            nthr: 30,
            task_number: 0,
            search_time_limit: 0,
            time_buffer: 300,
            sw: Instant::now(),
            queue_from_main_thread_p: r0,
            queue_to_main_thread_p: s0,
            queue_from_main_thread_v: r1,
            queue_to_main_thread_v: s1,
            //queue_from_main_thread_r: r2,
            queue_to_main_thread_r: s2,
            queue_from_main_thread_a: r2,
            tt1: tt0,
            is_abort: false,
            is_finished: false,
        }
    }

    pub fn gen_root_moves(mut self, am: &Attacks, cm: &CommonMap<'_>, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB]) {
        self.bt.root_moves = vec![];
        let mut temp_moves:Vec<u32> = vec![];
        let c = self.bt.color as usize;
        if is_attacked(&self.bt, self.bt.sq_king[c] as i8, c as i8, am) == 0 {
            let moves0 = gen_nocap(&self.bt, am);
            let moves1 = gen_cap(&self.bt, am);
            let moves2 = gen_drop(&mut self.bt, am);
            for m in moves0 {
                temp_moves.push(m);
            }
            for m in moves1 {
                temp_moves.push(m);
            }
            for m in moves2 {
                temp_moves.push(m);
            }
        }
        else {
            let moves = gen_evasion(&mut self.bt, am, ph);
            for m in moves {
                temp_moves.push(m);
            }
        }
        for m in temp_moves {
            if is_move_valid(&mut self.bt, m, am, cm, ph)
            {
                self.bt.root_moves.push(m);
            }
        }
    }

    pub fn root(mut self, am: &Attacks, cm: &CommonMap<'_>, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB], pctbl: &[BTreeMap<i8, Vec<i8>>; 2]){
        let mut result_vec:Vec<f32> = vec![];
        self.node_list = vec![];
        let mut root_node:Node = Node::new();
        self.node_list.push(root_node);

        let mut i:u32 = 0;
        for m in self.bt.root_moves.iter().clone() {
            let mut n:Node = Node::new();
            n.color = self.bt.root_color;
            n.parent_index = 0;
            n.this_index = i + 1;
            n.m = self.bt.root_moves[i as usize];
            self.node_list[0].child_indexes.push(i + 1);
            n.policy_result = self.root_output[i as usize];
            result_vec.push(self.root_output[i as usize]);
            self.node_list.push(n);
        }

        loop {
            //println!("root_loop");
            let duration = self.sw.elapsed().as_millis() as u32;
            //println!("{}", duration);
            //println!("{}", self.search_time_limit);
            if self.search_time_limit < duration {
                break;
            }
            let abort_signal = self.queue_from_main_thread_a.try_recv();
            if abort_signal.is_ok() {
                self.is_abort = true;
            }
            if self.is_abort {
                break;
            }
            let mut ucb1_vec:Vec<f32> = vec![];
            let mut t: u32 = 0;
            let mut i: usize= 0;
            let limit = self.bt.root_moves.len();
            while i < limit {
                t += self.node_list[i].playout_count;
                i += 1;
            }
            i = 1;
            while i < limit {
                let u: f32 = self.node_list[i].policy_result * f32::sqrt(t as f32) / (self.node_list[i].playout_count + 1) as f32;
                let mut q: f32 = 0.0;
                if self.node_list[i].eval_count > 0 && self.node_list[i].playout_count > 0 {
                    q = (1.0 - self.value_lambda) * (self.node_list[i].win_rate_sum / self.node_list[i].eval_count as f32) + self.value_lambda * (self.node_list[i].win_count as f32 / self.node_list[i].playout_count as f32);
                }
                ucb1_vec.push(u + q);
                i += 1;
            }
            let mut max_ucb1 = f32::MIN;
            let mut max_index: usize = 0;
            let mut index: usize = 0;
            for fv in ucb1_vec.clone() {
                if fv > max_ucb1 {
                    max_ucb1 = fv;
                    max_index = index;
                }
                index += 1;
            }
            max_index += 1;
            self.bt.do_move(self.bt.root_moves[max_index - 1], am, ph);
            if self.node_list[max_index].is_leaf {
                let duration = self.sw.elapsed().as_millis() as u32;
                if self.search_time_limit < (duration + self.time_buffer) {
                    break;
                }
                if self.is_abort {
                    break;
                }
                if self.node_list[max_index].trial_count >= self.nthr {
                    //println!("Next, Root Loop Node Expand.");
                    self.expand_node(self.bt.root_color ^ 1, max_index, self.bt.ply + 1, am, cm, ph, pctbl);
                    //println!("Root Loop Node Expanded.");
                    //return;
                    if self.is_abort {
                        break;
                    }
                } else {
                    // it may be better to deepcopy board.
                    let str_sfen = to_sfen(&self.bt, cm);
                    let bt = to_board(&str_sfen, am, cm, ph);
                    let result = self.play_out(bt, self.bt.root_color ^ 1, self.bt.ply + 1, am, cm, ph, pctbl);
                    self.node_list[max_index].playout_count += 1;
                    self.eval_node(max_index, cm);
                    if self.is_abort {
                        break;
                    }
                    self.update_param(max_index, result);
                    //println!("Harry Kane");
                    //return;
                }
            }
            else {
                let duration = self.sw.elapsed().as_millis() as u32;
                if self.search_time_limit < (duration + self.time_buffer) {
                    break;
                }
                if self.is_abort {
                    break;
                }
                //println!("yhyhyh");
                let temp = self.node_list[max_index].child_indexes.len();
                //println!("{}", temp);
                self.descend_node(max_index, self.bt.ply + 1, am, cm, ph, pctbl);
            }
            self.bt.undo_move(self.bt.root_moves[max_index - 1], am);
        }
        //println!("Search Finished!");
        self.is_finished = true;
        // root nodeの訪問回数とプレイアウト勝率を返す。
        let mut str_ret: String = String::new();
        let str_spc: String = String::from(" ");
        let str_cm: String = String::from(",");
        let mut idx: usize = 1;
        for m in self.bt.root_moves.clone() {
            str_ret += &move2csa(m);
            str_ret += &str_spc;
            str_ret += &self.node_list[idx].trial_count.to_string();
            str_ret += &str_spc;
            let mut win_rate:f32 = 0.0;
            if self.node_list[idx].trial_count > 0 {
                win_rate = self.node_list[idx].win_count.to_f32() / self.node_list[idx].trial_count.to_f32();
            }
            str_ret += &f32::to_string(&win_rate);
            if idx != self.bt.root_moves.len() {
                str_ret += &str_cm;
            }
            idx += 1;
        }
        //println!("{}", str_ret);
        let _ = self.queue_to_main_thread_r.send(str_ret);
        yield_now();
    }
    fn expand_node(&mut self, color: u8, parent_index: usize, ply: u16, am: &Attacks, cm: &CommonMap<'_>, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB], pctbl: &[BTreeMap<i8, Vec<i8>>; 2]) {
        let uret = is_attacked(&self.bt, self.bt.sq_king[color as usize] as i8, color as i8, am);
        //println!("expand_node0");
        // checks mate in 1 ply and declaration win.
        if uret == 0 && is_mate_in_1ply(&mut self.bt, am, pctbl) != 0 {
            self.node_list[parent_index].win_rate_sum = 0.0;
            self.node_list[parent_index].lost_rate_sum = 1.0;
            self.node_list[parent_index].eval_count += 1;
            return;
        }
        else {
            if is_attacked(&self.bt, self.bt.sq_king[(color ^ 1) as usize] as i8, (color ^ 1) as i8, am) == 0 {
                let iret =  self.bt.is_declaration_win(); 
                if iret == (color + 1) as i8 {
                    self.node_list[parent_index].win_rate_sum = 0.0;
                    self.node_list[parent_index].lost_rate_sum = 1.0;
                    self.node_list[parent_index].eval_count += 1;
                    return;
                }
                else if color == 0 && iret == 2 || color == 1 && iret == 1 {
                    self.node_list[parent_index].win_rate_sum = 1.0;
                    self.node_list[parent_index].lost_rate_sum = 0.0;
                    self.node_list[parent_index].eval_count += 1;
                    return;
                }
            }
        }
        //println!("expand_node1");
        // the case of checked.
        if uret != 0 {
            //println!("chavo");
            let evasion_moves = gen_evasion(&mut self.bt, am, ph);
            if evasion_moves.len() == 0 {
                self.node_list[parent_index].win_rate_sum = 1.0;
                self.node_list[parent_index].lost_rate_sum = 0.0;
                self.node_list[parent_index].eval_count += 1;
                return;
            }
        }
        //println!("expand_node2");
        let mut flag = false;
        let str_sfen = to_sfen(&self.bt, cm);
        let _ = self.queue_to_main_thread_p.send(str_sfen);
        yield_now();
        //while self.queue_from_main_thread_p.iter().count() == 0 {}
        // The format of data is as below.
        // "7776FU 0.65,2226FU 0.25,5556FU 0.1"
        //let str_result = self.queue_from_main_thread_p.recv().unwrap();
        let mut a2:String;
        loop {
            let abort_signal = self.queue_from_main_thread_a.try_recv();
            if abort_signal.is_ok() {
                self.is_abort = true;
                return;
            }

            let a = self.queue_from_main_thread_p.try_recv();
            //let dur = Duration::from_millis(1);
            //thread::sleep(dur);
            
            if !a.is_ok() {
                //println!("jnjnjn");
                continue;
            }
            else {
                //println!("sss");
                a2 = a.unwrap();
                break;
            }            
        }
        let str_result = a2;
        let s0: Vec<&str> = str_result.split(',').collect();
        //println!("child policy result = {}", str_result.clone());
        for s1 in s0.clone().iter_mut() {
            let mut n = Node::new();
            n.color = color;
            let temp_s = s1.to_string();
            let s2: Vec<&str> = temp_s.split(' ').collect();
            //println!("move={}", s2[0]);
            let m = csa2move(&self.bt, s2[0], cm);
            let ifrom = from(m);
            let ito = to(m);
            if ifrom < SQUARENB as u32 {
                // the case of discovered check.
                if is_pinned_on_king(&self.bt, ifrom as i8, ADIREC[ifrom as usize][ito as usize], color as i8, am) != 0 {
                    continue;
                }
            }
            let icap_pc = cap_piece(m);
            // The case of king capture move.
            // It's illegal.
            if icap_pc == KING as u32 {
                continue;
            }
            self.bt.do_move(m, am, ph);
            // the case of discovered check.
            if is_attacked(&self.bt, self.bt.sq_king[color as usize] as i8, color as i8, am) != 0 {
                self.bt.undo_move(m, am);
                continue;
            }
            n.this_index = self.node_list.len() as u32;
            n.parent_index = self.node_list[parent_index].this_index;
            n.m = m;
            self.node_list[parent_index].child_indexes.push(n.this_index);
            n.policy_result = s2[1].parse().unwrap();//already executed softmax function.
            // copy the board.
            let str_sfen = to_sfen(&self.bt, cm);
            let bt = to_board(&str_sfen, am, cm, ph);
            let result = self.play_out(bt, color ^ 1, ply + 1, am, cm, ph, pctbl);
            n.playout_count += 1;
            self.node_list.push(n);
            self.eval_node(self.node_list.len() - 1 as usize, cm);// self.node_list.len() equals to n.this_index.
            self.update_param(self.node_list.len() - 1 as usize, result);// self.node_list.len() equals to n.this_index.
            self.bt.undo_move(m, am);
            flag = true;
        }
        if flag == true {
            self.node_list[parent_index].is_leaf = false;
        } 
    }
    fn play_out(&mut self, mut bt: Board, start_color: u8, temp_ply: u16, am: &Attacks, cm: &CommonMap<'_>, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB], pctbl: &[BTreeMap<i8, Vec<i8>>; 2]) ->u8 {
        const ply_max: u16 = 384;
        let mut result :u8 = 2;// the result is draw as default.
        let mut ply = temp_ply;
        let mut color = start_color;
        while ply < ply_max {
            let mut moves:Vec<u32> = vec![];
            if is_attacked(&bt, bt.sq_king[color as usize] as i8, color as i8, am) == 0 {
                // the case of mate in 1 ply.
                if is_mate_in_1ply(&mut bt, am, pctbl) != 0 {
                    if color == bt.root_color {
                        result = 0; // the root color wins.
                    }
                    else {
                        result = 1; // the opponent color wins.
                    }
                    break;
                }
                let opponent_color = color ^ 1;
                // If color's king is in check, it cannot declaration win.
                if is_attacked(&bt, bt.sq_king[opponent_color as usize] as i8, opponent_color as i8, am) == 0 {
                    let iret = bt.is_declaration_win();
                    if iret != 0 {
                        // The case of declaration win.
                        // Both kings are not in check.
                        if iret == 1 && color == bt.root_color && color == 0 {
                            result = 0; // the root color wins and root color is black.
                            break;
                        }
                        else if iret == 2 && color == bt.root_color && color == 1 {
                            result = 1; // the opponent color wins and root color is white.
                            break;
                        } 
                    }
                }
                let no_capture_moves = gen_nocap(&bt, am);
                let capture_moves = gen_cap(&bt, &am);
                let drop_moves = gen_drop(&mut bt, am);
                for v in no_capture_moves {
                    moves.push(v);
                }
                for v in capture_moves {
                    moves.push(v);
                }
                for v in drop_moves {
                    moves.push(v);
                }
            }
            else
            {
                //println!("abcde");
                //print!("curt hennig");
                let evasion_moves = gen_evasion(&mut bt, am, ph);
                for v in evasion_moves {
                    moves.push(v);
                }
            }
            let mut legal_moves:Vec<u32> = vec![];
            for v in moves {
                if is_move_valid(&mut bt, v, am, cm, ph) {
                    legal_moves.push(v);
                }
            }
            // If there are no legal moves, this function is end.
            let num_legal_moves = legal_moves.len();
            if num_legal_moves == 0 {
                if color != bt.root_color {
                    result = 0;// the root color wins.
                }
                else {
                    result = 1;// the opponent color wins.
                }
                break;
            }
            let mut rng = rand::rng();
            let index = rng.random_range(0..num_legal_moves);
            let m = legal_moves[index];
            bt.do_move(m, am, ph);
            color ^= 1;
            ply += 1;
        }
        return result;
    }
    fn eval_node(&mut self, node_index: usize, cm: &CommonMap<'_>) {
        let b = self.tt1.value.try_read().unwrap().contains_key(&self.bt.current_hash);
        if b {
            let f = self.tt1.value.try_read().unwrap().get(&self.bt.current_hash).copied();
            //let f2 = self.tt1.value.try_read().unwrap().get(&self.bt.current_hash);
            self.node_list[node_index].win_rate_sum = 1.0 - f.unwrap();
            self.node_list[node_index].lost_rate_sum = f.unwrap();
            self.node_list[node_index].eval_count += 1;
            return;
        }
        let str_sfen = to_sfen(&self.bt, cm);
        //println!("{}", str_sfen);
        //println!("nwo sting 881");
        let _ = self.queue_to_main_thread_v.send(str_sfen);
        //println!("nwo sting 882");
        /*while self.queue_from_main_thread_v.iter().count() == 0 {
            // mils = Duration::from_millis(1);
            //thread::sleep(mils);
        }*/
        yield_now();
        let mut a2:String;
        loop {
            let abort_signal = self.queue_from_main_thread_a.try_recv();
            if abort_signal.is_ok() {
                self.is_abort = true;
                return;
            }
            let a = self.queue_from_main_thread_v.try_recv();
            //let dur = Duration::from_millis(1);
            //thread::sleep(dur);
            
            if !a.is_ok() {
                //println!("jjj");
                continue;
            }
            else {
                //println!("uuu");
                a2 = a.unwrap();
                break;
            }            
        }
        /*while !self.queue_from_main_thread_v.try_recv().is_ok() {

        }*/
        //println!("nwo sting 883");
        //let str_result = self.queue_from_main_thread_v.recv().unwrap();
        let str_result = a2;
        let v: f32 = str_result.parse().unwrap();
        //println!("nwo sting 886");
        self.node_list[node_index].win_rate_sum = 1.0 - v;
        self.node_list[node_index].lost_rate_sum = v;
        self.node_list[node_index].eval_count += 1;

        self.tt1.value.write().unwrap().insert(self.bt.current_hash, v);
    }
    fn update_param(&mut self, node_index: usize, result: u8) {
        self.node_list[node_index].trial_count += 1;
        if result == 0 {
            if self.node_list[node_index].color == self.bt.root_color {
                self.node_list[node_index].win_count += 1;
            }
            else {
                self.node_list[node_index].lost_count += 1;
            }
        }
        else if result == 1 {
            if self.node_list[node_index].color == self.bt.root_color {
                self.node_list[node_index].lost_count += 1;
            }
            else {
                self.node_list[node_index].win_count += 1;               
            }
        }
        else {
            self.node_list[node_index].draw_count += 1;
        }
        let mut delta: f32 = 0.0;
        let mut delta2: f32 = 0.0;
        if self.node_list[node_index].color == self.bt.root_color {
            delta = self.node_list[node_index].win_rate_sum;
            delta2 = self.node_list[node_index].lost_rate_sum;
        }
        else {
            delta = self.node_list[node_index].lost_rate_sum;
            delta2 = self.node_list[node_index].win_rate_sum;
        }
        if self.node_list[node_index].parent_index == 0 {
            return;
        }
        loop {
            let index = self.node_list[node_index].parent_index as usize;
            self.node_list[index].trial_count += 1;
            self.node_list[index].playout_count += 1;
            if result == 0 {
                if self.node_list[index].color == self.bt.root_color {
                    self.node_list[index].win_count += 1;
                }
                else {
                    self.node_list[index].lost_count += 1;
                }
            }
            else if result == 1 {
                if self.node_list[index].color == self.bt.root_color {
                    self.node_list[index].lost_count += 1;
                }
                else {
                    self.node_list[index].win_count += 1;
                }
            }
            else {
                self.node_list[index].draw_count += 1;
            }
            if self.node_list[index].color == self.bt.root_color {
                self.node_list[index].win_rate_sum += delta;
                self.node_list[index].lost_rate_sum += delta2;
            }
            else {
                self.node_list[index].win_rate_sum += delta2;
                self.node_list[index].lost_rate_sum += delta;
            }
            self.node_list[index].eval_count += 1;
            if self.node_list[index].parent_index == 0 {
                break;
            }
        }
    }
    fn ascend_node(&mut self, node_index: usize, result: i8, am: &Attacks) {
        self.node_list[node_index].trial_count += 1;
        if result == 0 {
            if self.node_list[node_index].color == self.bt.root_color {
                self.node_list[node_index].win_count += 1;
            }
            else {
                self.node_list[node_index].lost_count += 1;
            }
        }
         else if result == 1 {
            if self.node_list[node_index].color == self.bt.root_color {
                self.node_list[node_index].lost_count += 1;
            }
            else {
                self.node_list[node_index].win_count += 1;
            }
        }
        else {
            self.node_list[node_index].draw_count += 1;
        }
        let mut delta: f32 = 0.0;
        let mut delta2: f32 = 0.0;
        if self.node_list[node_index].color == self.bt.root_color {
            delta = self.node_list[node_index].win_rate_sum;
            delta2 = self.node_list[node_index].lost_rate_sum;
        }
        else {
            delta = self.node_list[node_index].lost_rate_sum;
            delta2 = self.node_list[node_index].win_rate_sum;
        }
        if self.node_list[node_index].parent_index == 0 {
            return;
        }
        //let mut temp_color = color;
        loop {
            let index = self.node_list[node_index].parent_index as usize;
            self.node_list[index].trial_count += 1;
            self.node_list[index].playout_count += 1;
            if result == 0 {
                if self.node_list[index].color == self.bt.root_color {
                    self.node_list[index].win_count += 1;
                }
                else {
                    self.node_list[index].lost_count += 1;
                }
            }
            else if result == 1 {
                if self.node_list[index].color == self.bt.root_color {
                    self.node_list[index].lost_count += 1;
                }
                else {
                    self.node_list[index].win_count += 1;
                }
            }
            else {
                self.node_list[index].draw_count += 1;
            }
            if self.node_list[index].color == self.bt.root_color {
                self.node_list[index].win_rate_sum += delta;
                self.node_list[index].lost_rate_sum += delta2;
            }
            else {
                self.node_list[index].win_rate_sum += delta2;
                self.node_list[index].lost_rate_sum += delta;
            }
            self.node_list[index].eval_count += 1;
            if self.node_list[index].parent_index == 0 {
                break;
            }
            self.bt.undo_move(self.node_list[index].m, am);
            //temp_color ^= 1;
        }
    }
    fn descend_node(&mut self, node_index: usize, ply:u16, am: &Attacks, cm: &CommonMap<'_>, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB], pctbl: &[BTreeMap<i8, Vec<i8>>; 2]) {
        if self.node_list[node_index].child_indexes.len() == 0 {
            return;
        }
        let mut idx: usize = 0;
        //println!("aaannnmmm");
        //let mut flag = false;
        loop {
            let duration = self.sw.elapsed().as_millis() as u32;
            if self.search_time_limit < (duration + self.time_buffer) {
                break;
            }
            let abort_signal = self.queue_from_main_thread_a.try_recv();
            if abort_signal.is_ok() {
                self.is_abort = true;
                return;
            }
            if self.is_abort {
                break;
            }
            let mut ucb1_vec:Vec<f32> = vec![];
            let mut t: u32 = 0;
            let mut i: usize= 0;
            let limit = self.node_list[node_index].child_indexes.len();
            while i < limit {
                idx = self.node_list[node_index].child_indexes[i] as usize;
                t += self.node_list[idx].playout_count;
                i += 1;
            }
            i = 0;
            while i < limit {
                idx = self.node_list[node_index].child_indexes[i] as usize;
                let u: f32 = self.node_list[idx].policy_result * f32::sqrt(t as f32) / (self.node_list[idx].playout_count + 1) as f32;
                let mut q: f32 = 0.0;
                if self.node_list[idx].eval_count > 0 && self.node_list[idx].playout_count > 0 {
                    q = (1.0 - self.value_lambda) * (self.node_list[idx].win_rate_sum / self.node_list[idx].eval_count as f32) + self.value_lambda * (self.node_list[idx].win_count as f32 / self.node_list[idx].playout_count as f32);
                }
                ucb1_vec.push(u + q);
                i += 1;
            }
            let mut max_ucb1 = f32::MIN;
            let mut max_index: usize = 0;
            let mut index: usize = 0;
            for fv in ucb1_vec.clone() {
                if fv > max_ucb1 {
                    max_ucb1 = fv;
                    max_index = index;
                }
                index += 1;
            }
            //max_index += 1;
            idx = self.node_list[node_index].child_indexes[max_index] as usize;
            self.bt.do_move(self.node_list[idx].m, am, ph);
            if self.node_list[idx].is_leaf {
                let duration = self.sw.elapsed().as_millis() as u32;
                if self.search_time_limit < (duration + self.time_buffer) {
                    loop {
                        let index = self.node_list[index].parent_index as usize;
                        if self.node_list[index].parent_index == 0 {
                            //println!("descend0");
                            break;
                        }
                        self.bt.undo_move(self.node_list[index].m, am);
                    }
                    //println!("descend1");
                    break;
                }
                if self.is_abort {
                    break;
                }
                if self.node_list[idx].trial_count >= self.nthr {
                    self.expand_node(self.bt.color, idx, ply + 1, am, cm, ph, pctbl);
                    if self.is_abort {
                        break;
                    }
                }
                else {
                    // copy the board.
                    let str_sfen = to_sfen(&self.bt, cm);
                    let bt = to_board(&str_sfen, am, cm, ph);
                    let result = self.play_out(bt, self.bt.color ^ 1, ply + 1, am, cm, ph, pctbl);
                    self.node_list[idx].playout_count += 1;
                    self.eval_node(idx as usize, cm);// self.node_list.len() equals to n.this_index.
                    if self.is_abort {
                        break;
                    }
                    self.bt.undo_move(self.node_list[idx].m, am);
                    self.ascend_node(node_index, result as i8, am);
                    //println!("descend2");
                    return;
                }
            }
            else {
                let duration = self.sw.elapsed().as_millis() as u32;
                if self.search_time_limit < (duration + self.time_buffer) {
                    loop {
                        let index = self.node_list[index].parent_index as usize;
                        if self.node_list[index].parent_index == 0 {
                            break;
                        }
                        self.bt.undo_move(self.node_list[index].m, am);
                    }
                    if self.is_abort {
                        break;
                    }
                    self.descend_node(idx, ply + 1, am, cm, ph, pctbl);
                    //println!("descend3");
                    return;
                }
            }
        }
        //println!("descend4");
    }
}