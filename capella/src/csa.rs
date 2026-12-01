use std::println;

use crate::board;
use crate::common::PROMOTE;
use crate::common::SQUARENB;
use crate::map;
use crate::piece::KING;
use crate::r#move;
use crate::r#move::from;
use crate::r#move::to;
use crate::r#move::piece_type;
use crate::r#move::flag_promo;
use crate::common::STRCSA;
use crate::common::STRPIECE;

pub fn csa2move(bt: &crate::Board, vec: &str, cm: &crate::CommonMap) ->u32{
    //let ifrom = 0u8;
    //let slice = &vec[0..1];
    let mut ifrom = cm.csa_to_sq[&vec[0..2]];
    let ito = cm.csa_to_sq[&vec[2..4]];
    let index :usize = ito.into();
    let index2 :usize = ifrom.into();
    let mut ipiece = cm.spc_to_ipc[&vec[4..6]];
    if ifrom == SQUARENB as u8 {
        ifrom += ipiece - 1;
    }
    let icap_piece = bt.board[index].abs();
    //let temp_ipiece = bt.board[index2].abs();
    let mut temp_ipiece = 0;
    if ifrom < SQUARENB as u8{
        temp_ipiece = bt.board[index2].abs();
    }
    let mut promo = 0;
    if ipiece > KING.try_into().unwrap() && ipiece != temp_ipiece as u8
    {
        promo = 1;
        ipiece -= PROMOTE as u8;
    }
    let m = r#move::pack(ifrom.into(), ito.into(), ipiece.into(), icap_piece.try_into().unwrap(), promo);
    return m;
}

pub fn move2csa(m: u32) -> String {
    let mut s = String::from("");
    let sf = STRCSA[from(m) as usize];
    let st = STRCSA[to(m) as usize];
    let sp: &str; 
    if flag_promo(m) == 0 {
        sp = STRPIECE[piece_type(m) as usize];
    }
    else {
        sp = STRPIECE[(piece_type(m) + 8) as usize];
    }
    s += sf;
    s += st;
    s += sp;
    return s;
}
