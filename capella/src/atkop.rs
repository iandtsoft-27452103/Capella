use crate::common::SQUARENB;
use crate::common::DELTATABLE;
use crate::common::SIGNTABLE;
use crate::common::PROMOTE;
use crate::common::BBFULL;
use crate::piece::PAWN;
use crate::piece::LANCE;
use crate::piece::KNIGHT;
use crate::piece::SILVER;
use crate::piece::GOLD;
use crate::piece::BISHOP;
use crate::piece::ROOK;
use crate::piece::KING;
use crate::piece::PRO_PAWN;
use crate::piece::PRO_LANCE;
use crate::piece::PRO_KNIGHT;
use crate::piece::PRO_SILVER;
use crate::piece::HORSE;
use crate::piece::DRAGON;
use crate::attacks;
use crate::board;
use crate::hash;
use crate::r#move;
use crate::tt;
use crate::attacks::Attacks;
//use crate::map::CommonMap;
use crate::board::Board;
use crate::direction::DIREC_MISC;
use crate::direction::DIREC_FILE_U2D;
use crate::direction::DIREC_RANK_L2R;
use crate::direction::DIREC_DIAG1_U2D;
use crate::direction::DIREC_DIAG2_U2D;
use crate::direction::ADIREC;

pub fn is_pinned_on_king(bt: &Board, sq: i8, idirec: i8, color: i8, am: &attacks::Attacks) ->u128{
    let bb_occupied = bt.bb_occupied[0] | bt.bb_occupied[1];
    let abs_idirec = idirec.abs();
    let usq = sq as usize;
    let local_color = color as usize;
    let usqk = bt.sq_king[local_color] as usize;
    let bb_ret:u128 = match abs_idirec {
    DIREC_FILE_U2D => {
        let mut bb_attacks = am.abb_file_attacks[usq][&(bb_occupied & am.abb_file_mask[usq])];
        let u0 = ROOK as usize;
        let u1 = DRAGON as usize;
        let u2 = LANCE as usize;
        if bb_attacks & am.abb_mask[usqk] > 0
        {
            bb_attacks &= bt.bb_piece[local_color ^ 1][u0] | bt.bb_piece[local_color ^ 1][u1] | bt.bb_piece[local_color ^ 1][u2];
        }
        else {
            bb_attacks = 0;
        }
        return bb_attacks;
    },
    DIREC_RANK_L2R => {
        let mut bb_attacks = am.abb_rank_attacks[usq][&(bb_occupied & am.abb_rank_mask[usq])];
        let u0 = ROOK as usize;
        let u1 = DRAGON as usize;
        if bb_attacks & am.abb_mask[usqk] > 0
        {
            bb_attacks &= bt.bb_piece[local_color ^ 1][u0] | bt.bb_piece[local_color ^ 1][u1];
        }
        else {
            bb_attacks = 0;
        }
        return bb_attacks;
    },
    DIREC_DIAG1_U2D => {
        let mut bb_attacks = am.abb_diag1_attacks[usq][&(bb_occupied & am.abb_diag1_mask[usq])];
        let u0 = BISHOP as usize;
        let u1 = HORSE as usize;
        if bb_attacks & am.abb_mask[usqk] > 0
        {
            bb_attacks &= bt.bb_piece[local_color ^ 1][u0] | bt.bb_piece[local_color ^ 1][u1];
        }
        else {
            bb_attacks = 0;
        }
        return bb_attacks;
    },
    DIREC_DIAG2_U2D => {
        let mut bb_attacks = am.abb_diag2_attacks[usq][&(bb_occupied & am.abb_diag2_mask[usq])];
        let u0 = BISHOP as usize;
        let u1 = HORSE as usize;
        if bb_attacks & am.abb_mask[usqk] > 0
        {
            bb_attacks &= bt.bb_piece[local_color ^ 1][u0] | bt.bb_piece[local_color ^ 1][u1];
        }
        else {
            bb_attacks = 0;
        }
        return bb_attacks;
    },
    _ => { return 0; }
    };
    return bb_ret;
}

pub fn attacks_to_piece(bt: &Board, sq: i8, color:i8, am: &attacks::Attacks) ->u128{
    let bb_occupied = bt.bb_occupied[0] | bt.bb_occupied[1];
    let local_color = color as usize;
    let mut upc = PAWN as usize;
    let mut usq = sq as usize;
    let mut bb_ret = bt.bb_piece[local_color][upc] & am.abb_piece_attacks[local_color ^ 1][upc][usq];
    upc = KNIGHT as usize;
    bb_ret |= bt.bb_piece[local_color][upc] & am.abb_piece_attacks[local_color ^ 1][upc][usq];
    upc = SILVER as usize;
    bb_ret |= bt.bb_piece[local_color][upc] & am.abb_piece_attacks[local_color ^ 1][upc][usq];
    upc = PRO_PAWN as usize;
    let mut bb_total_gold = bt.bb_piece[local_color][upc] & am.abb_piece_attacks[local_color ^ 1][upc][usq];
    upc = PRO_LANCE as usize;
    bb_total_gold |= bt.bb_piece[local_color][upc] & am.abb_piece_attacks[local_color ^ 1][upc][usq];
    upc = PRO_KNIGHT as usize;
    bb_total_gold |= bt.bb_piece[local_color][upc] & am.abb_piece_attacks[local_color ^ 1][upc][usq];
    upc = PRO_SILVER as usize;
    bb_total_gold |= bt.bb_piece[local_color][upc] & am.abb_piece_attacks[local_color ^ 1][upc][usq];
    upc = GOLD as usize;
    bb_total_gold |= bt.bb_piece[local_color][upc] & am.abb_piece_attacks[local_color ^ 1][upc][usq];
    bb_ret |= bb_total_gold & am.abb_piece_attacks[local_color ^ 1][upc][usq];
    upc = HORSE as usize;
    let mut bb_hdk = bt.bb_piece[local_color][upc];
    let mut bb_bh = bt.bb_piece[local_color][upc];
    upc = DRAGON as usize;
    bb_hdk |= bt.bb_piece[local_color][upc];
    let mut bb_rd = bt.bb_piece[local_color][upc];
    upc = KING as usize;
    bb_hdk |= bt.bb_piece[local_color][upc];
    bb_ret |= bb_hdk & am.abb_piece_attacks[local_color ^ 1][upc][usq];
    upc = BISHOP as usize;
    bb_bh |= bt.bb_piece[local_color][upc];
    bb_ret |= bb_bh & am.abb_diagonal_attacks[usq][&(am.abb_diagonal_mask[usq] & bb_occupied)];
    upc = ROOK as usize;
    bb_rd |= bt.bb_piece[local_color][upc];
    bb_ret |= bb_rd & am.abb_cross_attacks[usq][&(am.abb_cross_mask[usq] & bb_occupied)];
    let bb_lance_attacks = am.abb_lance_attacks[local_color ^ 1][usq][&(am.abb_lance_mask[local_color ^ 1][usq] & bb_occupied)];
    upc = LANCE as usize;
    bb_ret |= bt.bb_piece[local_color][upc] & bb_lance_attacks;
    return bb_ret;
}

pub fn attacks_to_long_piece(bt: &Board, sq: i8, color:i8, am: &attacks::Attacks) ->u128{
    let bb_occupied = bt.bb_occupied[0] | bt.bb_occupied[1];
    let local_color = color as usize;
    let mut bb_ret: u128 = 0;
    let mut upc = HORSE as usize;
    let mut usq = sq as usize;
    let mut bb_bh = bt.bb_piece[local_color][upc];
    upc = BISHOP as usize;
    bb_bh |= bt.bb_piece[local_color][upc];
    bb_ret |= bb_bh & am.abb_diagonal_attacks[usq][&(am.abb_diagonal_mask[usq] & bb_occupied)];
    upc = DRAGON as usize;
    let mut bb_rd = bt.bb_piece[local_color][upc];
    upc = ROOK as usize;
    bb_rd |= bt.bb_piece[local_color][upc];
    bb_ret |= bb_rd & am.abb_cross_attacks[usq][&(am.abb_cross_mask[usq] & bb_occupied)];
    let bb_lance_attacks = am.abb_lance_attacks[local_color ^ 1][usq][&(am.abb_lance_mask[local_color ^ 1][usq] & bb_occupied)];
    upc = LANCE as usize;
    bb_ret |= bt.bb_piece[local_color][upc] & bb_lance_attacks;
    return bb_ret;
}

pub fn is_mate_pawn_drop(bt: & mut Board, sq_drop: i8, color:i8, am: &attacks::Attacks) ->bool{
    let bb_occupied = bt.bb_occupied[0] | bt.bb_occupied[1];
    let local_color = color as usize;
    let usq = sq_drop as usize;
    if local_color == 1
    {
        if (sq_drop - 9) >= 0 && bt.board[usq - 9] != -KING
        {
            return false;
        }
    }
    else
    {
        if (sq_drop + 9) < SQUARENB.try_into().unwrap()  && bt.board[usq + 9] != KING
        {
            return false;
        }
    }
    let mut upc = KNIGHT as usize;
    let mut bb_sum = bt.bb_piece[local_color][upc] & am.abb_piece_attacks[local_color ^ 1][upc][usq];
    upc = SILVER as usize;
    bb_sum |= bt.bb_piece[local_color][upc] & am.abb_piece_attacks[local_color ^ 1][upc][usq];
    upc = PRO_PAWN as usize;
    let mut bb_total_gold = bt.bb_piece[local_color][upc] & am.abb_piece_attacks[local_color ^ 1][upc][usq];
    upc = PRO_LANCE as usize;
    bb_total_gold |= bt.bb_piece[local_color][upc] & am.abb_piece_attacks[local_color ^ 1][upc][usq];
    upc = PRO_KNIGHT as usize;
    bb_total_gold |= bt.bb_piece[local_color][upc] & am.abb_piece_attacks[local_color ^ 1][upc][usq];
    upc = PRO_SILVER as usize;
    bb_total_gold |= bt.bb_piece[local_color][upc] & am.abb_piece_attacks[local_color ^ 1][upc][usq];
    upc = GOLD as usize;
    bb_total_gold |= bt.bb_piece[local_color][upc] & am.abb_piece_attacks[local_color ^ 1][upc][usq];
    bb_sum |= bb_total_gold & am.abb_piece_attacks[local_color ^ 1][upc][usq];
    upc = BISHOP as usize;
    let bb_bh = bt.bb_piece[local_color][upc] | bt.bb_piece[local_color][upc + PROMOTE];
    bb_sum |= bb_bh & am.abb_diagonal_attacks[usq][&(am.abb_diagonal_mask[usq] & bb_occupied)];
    upc = ROOK as usize;
    let bb_rd = bt.bb_piece[local_color][upc] | bt.bb_piece[local_color][upc + PROMOTE];
    bb_sum |= bb_bh & am.abb_cross_attacks[usq][&(am.abb_cross_mask[usq] & bb_occupied)];
    upc = HORSE as usize;
    let bb_hd = bt.bb_piece[local_color][upc] | bt.bb_piece[local_color][upc + 1];
    upc = KING as usize;
    bb_sum |= bb_hd & am.abb_piece_attacks[local_color][upc][usq];
    while bb_sum != 0
    {
        let ifrom:i8 = (80 - bb_sum.trailing_zeros()) as i8;
        let ufrom = ifrom as usize;
        let icolor = color as i8;
        bb_sum ^= am.abb_mask[ufrom];
        if is_discover_king(&bt, ifrom, sq_drop, icolor, &am) == true
        {
            continue;
        }
        return false;
    }
    let uking = bt.sq_king[local_color] as usize;
    let mut bret = true;
    bt.bb_occupied[local_color ^ 1] ^= am.abb_mask[usq];
    let mut bb_move = am.abb_piece_attacks[local_color][upc][uking] & !bt.bb_occupied[local_color] & BBFULL;
    while bb_move != 0
    {
        let ito  = 80 - bb_move.trailing_zeros();
        let uto = ito as usize;
        if is_attacked(&bt, ito as i8, color as i8, &am) == 0
        {
            bret = false;
            break;
        }
        bb_move ^= am.abb_mask[uto];
    }
    bt.bb_occupied[local_color ^ 1] ^= am.abb_mask[usq];
    return bret;// 後で変更する。
}

pub fn is_attacked(bt: &Board, sq: i8, color:i8, am: &attacks::Attacks) ->u128{
    let mut bb_ret = 0;
    let bb_occupied = bt.bb_occupied[0] | bt.bb_occupied[1];
    let local_color = color as usize;
    let index = sq + DELTATABLE[local_color];
    let usq = sq as usize;
    if index >= 0 && index < SQUARENB.try_into().unwrap()
    {
        let ui = index as usize;
        if bt.board[ui] == (SIGNTABLE[local_color] * PAWN)
        {
            bb_ret =  am.abb_mask[ui];
        }
    }
    let mut upc = KNIGHT as usize;
    bb_ret |= bt.bb_piece[local_color ^ 1][upc] & am.abb_piece_attacks[local_color][upc][usq];
    upc = SILVER as usize;
    bb_ret |= bt.bb_piece[local_color ^ 1][upc] & am.abb_piece_attacks[local_color][upc][usq];
    upc = PRO_PAWN as usize;
    let mut bb_total_gold = bt.bb_piece[local_color ^ 1][upc] & am.abb_piece_attacks[local_color][upc][usq];
    upc = PRO_LANCE as usize;
    bb_total_gold |= bt.bb_piece[local_color ^ 1][upc] & am.abb_piece_attacks[local_color][upc][usq];
    upc = PRO_KNIGHT as usize;
    bb_total_gold |= bt.bb_piece[local_color ^ 1][upc] & am.abb_piece_attacks[local_color][upc][usq];
    upc = PRO_SILVER as usize;
    bb_total_gold |= bt.bb_piece[local_color ^ 1][upc] & am.abb_piece_attacks[local_color][upc][usq];
    upc = GOLD as usize;
    bb_total_gold |= bt.bb_piece[local_color ^ 1][upc] & am.abb_piece_attacks[local_color][upc][usq];
    bb_ret |= bb_total_gold & am.abb_piece_attacks[local_color][upc][usq];
    upc = HORSE as usize;
    let mut bb_hdk = bt.bb_piece[local_color ^ 1][upc];
    let mut bb_bh = bt.bb_piece[local_color ^ 1][upc];
    upc = DRAGON as usize;
    bb_hdk |= bt.bb_piece[local_color ^ 1][upc];
    let mut bb_rd = bt.bb_piece[local_color ^ 1][upc];
    upc = KING as usize;
    bb_hdk |= bt.bb_piece[local_color ^ 1][upc];
    bb_ret |= bb_hdk & am.abb_piece_attacks[local_color][upc][usq];
    upc = BISHOP as usize;
    bb_bh |= bt.bb_piece[local_color ^ 1][upc];
    bb_ret |= bb_bh & am.abb_diagonal_attacks[usq][&(am.abb_diagonal_mask[usq] & bb_occupied)];
    upc = ROOK as usize;
    bb_rd |= bt.bb_piece[local_color ^ 1][upc];
    bb_ret |= bb_rd & am.abb_cross_attacks[usq][&(am.abb_cross_mask[usq] & bb_occupied)];
    let bb_lance_attacks = am.abb_lance_attacks[local_color][usq][&(am.abb_lance_mask[local_color][usq] & bb_occupied)];
    upc = LANCE as usize;
    bb_ret |= bt.bb_piece[local_color ^ 1][upc] & bb_lance_attacks;
    return bb_ret;
}

pub fn is_attacked_by_long_pieces(bt: Board, sq: i8, color:i8, am: attacks::Attacks) ->u128{
    let mut bb_ret = 0;
    let bb_occupied = bt.bb_occupied[0] | bt.bb_occupied[1];
    let local_color = color as usize;
    let usq = sq as usize;
    let mut upc = HORSE as usize;
    let mut bb_bh = bt.bb_piece[local_color ^ 1][upc];
    upc = DRAGON as usize;
    let mut bb_rd = bt.bb_piece[local_color ^ 1][upc];
    upc = KING as usize;
    upc = BISHOP as usize;
    bb_bh |= bt.bb_piece[local_color ^ 1][upc];
    bb_ret |= bb_bh & am.abb_diagonal_attacks[usq][&(am.abb_diagonal_mask[usq] & bb_occupied)];
    upc = ROOK as usize;
    bb_rd |= bt.bb_piece[local_color ^ 1][upc];
    bb_ret |= bb_rd & am.abb_cross_attacks[usq][&(am.abb_cross_mask[usq] & bb_occupied)];
    let bb_lance_attacks = am.abb_lance_attacks[local_color][usq][&(am.abb_lance_mask[local_color][usq] & bb_occupied)];
    upc = LANCE as usize;
    bb_ret |= bt.bb_piece[local_color ^ 1][upc] & bb_lance_attacks;
    return bb_ret;
}

// C#でのIsDiscoverKing2と同等の処理を行う場合は、この関数に渡す前にfrom位置のbb_pieceとbb_occupiedを元に戻しておく。
pub fn is_discover_king(bt: &Board, ifrom: i8, ito: i8, color: i8, am: &attacks::Attacks) ->bool{
    let uf = ifrom as usize;
    let ut = ito as usize;
    let local_color = color as usize;
    let icolor = color as i8;
    let usqk = bt.sq_king[local_color] as usize;
    let idirec = ADIREC[uf][ut];
    let mut b = false;
    if idirec != DIREC_MISC && idirec != ADIREC[usqk][ut] && is_pinned_on_king(bt, ifrom, idirec, icolor, am) != 0
    {
        b = true;
    }
    return b;
}

pub fn is_discover_king2(bt: &Board, ifrom: i8, ito: i8, color: i8, am: &attacks::Attacks) ->bool{
    let uf = ifrom as usize;
    let ut = ito as usize;
    let local_color = color as usize;
    let icolor = color as i8;
    let usqk = bt.sq_king[local_color] as usize;
    let idirec = ADIREC[uf][ut];
    let in_check = is_attacked(bt, bt.sq_king[local_color] as i8, color, am);
    if in_check > 0 {
        return true;
    }
    let mut b = false;
    if idirec != DIREC_MISC && idirec != ADIREC[usqk][ut] && is_pinned_on_king(bt, ifrom, idirec, icolor, am) != 0
    {
        b = true;
    }
    return b;
}
