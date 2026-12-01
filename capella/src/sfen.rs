use crate::attacks;
use crate::color::{BLACK, WHITE};
use crate::common::{COLORNB, FILE9, FILETABLE, HANDHASH, HANDMASK, HANDREVBIT, MOVESMAX, PLYMAX, PROMOTE, SETEMPTYNUM, SETHANDNUM, SIGNTABLE, SQUARENB, PIECENB};
use crate::board::Board;
use crate::hash::hash_func;
use crate::map::CommonMap;
use crate::piece::ROOK;
use crate::piece::PAWN;
use crate::piece::EMPTY;
use crate::piece::KING;

pub fn to_sfen(bt: &Board, cm: &CommonMap<'_>) ->String {
    let mut flag = false;
    let mut str_sfen:String = String::new();
    let mut i = 0;
    let mut empty_count = 0;
    while i < SQUARENB {
        let str_piece = cm.str_sfen_pc[&bt.board[i]];
        if str_piece == "" {
            empty_count += 1;
            flag = true;
        } else {
            if flag {
                flag = false;
                let s = empty_count.to_string();
                str_sfen.push_str(&s);
                empty_count = 0;
            }
            let s2 = str_piece.to_string();
            str_sfen.push_str(&s2);
        }
        if i != (SQUARENB - 1) && FILETABLE[i] == FILE9{
            if empty_count > 0 {
                flag = false;
                let s = empty_count.to_string();
                str_sfen.push_str(&s);
                empty_count = 0;
            }
            str_sfen.push('/');
        }
        i += 1;
    }
    if bt.color == 0 {
        str_sfen.push_str(" b ");
    } else {
        str_sfen.push_str(" w ");
    }
    //let mut l = 0;
    if bt.hand[0] == 0 && bt.hand[1] == 0 {
        str_sfen.push_str("-");
    } else {
        for j in 0..COLORNB {
            let mut k = ROOK;
            while k >= PAWN {
                let num = (bt.hand[j] & HANDMASK[k as usize]) >> (HANDREVBIT[k as usize] as u32);
                if num == 0 {
                    k -= 1;
                    continue;
                }
                if num > 0 {
                    let idx = k * -SIGNTABLE[j];
                    if num == 1 {
                        //l = -SIGNTABLE[j as usize] * k;
                        str_sfen += cm.str_sfen_pc[&idx]
                    } else if num > 1 {
                        //l = -SIGNTABLE[j as usize] * k;
                        let s = num.to_string();
                        str_sfen += &s;
                        str_sfen += cm.str_sfen_pc[&idx];
                    }
                }
                k -= 1;
            }
        }
    }
    str_sfen += " 1";
    return str_sfen;
}

fn get_char_as_str(s: &str, index: usize) -> Option<&str> {
    let mut iter = s.char_indices();
    let (start, _) = iter.nth(index)?;
    let (end, _) = iter.next().unwrap_or((s.len(), '\0'));
    Some(&s[start..end])
}

pub fn to_board(str_sfen: &str, am: &attacks::Attacks, cm: &CommonMap<'_>, ph:&[[[u128; SQUARENB]; PIECENB]; COLORNB]) ->Board {
    let mut occ: [u128; 2] = [0, 0];
    let mut pc: [[u128; 16]; 2] = [[0;16],[0;16]];
    let mut ha: [u32; COLORNB] = [0, 0];
    //let mut sq_k: [u8; COLORNB] = [76, 4];
    let mut sq_k: [u8; COLORNB] = [0, 0];
    let mut bt_a: [i8; SQUARENB] = [0;81];
    let mut r_c: u8 = 0;
    let mut rmoves:Vec<u32> = vec![];
    let mut prev_h: u128 = 0;
    let mut cur_h: u128 = 0;
    let mut h_ar: [u128; PLYMAX] = [0; PLYMAX];
    let mut temp_ply: u16 = 0;
    let mut bt: Board = Board{bb_occupied: occ, bb_piece: pc, hand: ha, sq_king: sq_k, board: bt_a, color: r_c, root_color: r_c, root_moves: rmoves, prev_hash: prev_h, current_hash: cur_h, hash_array: h_ar, ply: temp_ply};
    
    let mut flag = false;
    let mut int_pc = 0;
    let str_temp: Vec<&str> = str_sfen.splitn(4, ' ').collect();
    let str_board = str_temp[0];
    let limit = str_board.len() as i32;
    let mut sq : i32 = 0;
    let mut j = 0;
    while j < limit {
        let s0 = get_char_as_str(str_board, j as usize);
        let s: &str = s0.unwrap_or("default");
        if s.eq("+") {
            flag = true;
        }
        else if s.eq("/") {
            j += 1;
            continue;
        } else {
            if SETEMPTYNUM.contains(&s) {
                let empty_num = cm.int_empty_num[&s];
                let mut k: u8 = 0;
                while k < empty_num {
                    bt.board[sq as usize] = EMPTY;
                    sq += 1;
                    k += 1;
                }
            } else {
                let mut int_pc = cm.int_pc[&s];
                if int_pc > 0 {
                    if flag == true {
                        int_pc += PROMOTE as i8;
                        flag = false;
                    }
                    bt.bb_piece[BLACK as usize][int_pc as usize] |= am.abb_mask[sq as usize];
                    bt.bb_occupied[BLACK as usize] |= am.abb_mask[sq as usize];
                    if int_pc == KING as i8 {
                        bt.sq_king[BLACK as usize] = sq as u8;
                    }
                } else {
                    if flag == true {
                        int_pc -= PROMOTE as i8;
                        flag = false;
                    }
                    bt.bb_piece[WHITE as usize][-int_pc as usize] |= am.abb_mask[sq as usize];
                    bt.bb_occupied[WHITE as usize] |= am.abb_mask[sq as usize];
                    if int_pc == -KING as i8 {
                        bt.sq_king[WHITE as usize] = sq as u8;
                    }
                }
                bt.board[sq as usize] = int_pc;
                sq += 1;
            }
        }
        j += 1
    }
    let str_color = str_temp[1];
    bt.root_color = cm.num_color[str_color];
    bt.color = cm.num_color[str_color];
    let str_hand = str_temp[2];
    let limit2 = str_hand.len() as i32;
    flag = false;
    j = 0;
    let mut num = 1;
    while j < limit2 {
        let s0 = get_char_as_str(str_hand, j as usize);
        let s: &str = s0.unwrap_or("default");
        if s == "-" {
            break;
        }

        if s == "1" && !flag {
            flag = true;
        }
        else {
            if flag {
                num = 10 + cm.int_hand_num[&s];
                flag = false;
            }
            else {
                if SETHANDNUM.contains(&s) {
                    num = cm.int_hand_num[&s];
                }
                else {
                    int_pc = cm.int_pc[&s];
                    let mut color = 0;
                    if int_pc > 0 {
                        color = BLACK;
                    }
                    else {
                        color = WHITE;
                        int_pc = -int_pc;
                    }
                    let mut k = 0;
                    while k < num {
                        bt.hand[color as usize] += HANDHASH[int_pc as usize];
                        k += 1;
                    }
                    num = 1;
                }
            }
        }
        j += 1;
    }
    bt.current_hash = hash_func(&bt, am, ph);
    bt.hash_array[0] = bt.prev_hash;
    bt.hash_array[1] = bt.current_hash;
    bt.ply = 1;
    return bt;
}