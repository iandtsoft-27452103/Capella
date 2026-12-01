use std::vec;

use crate::common::SQUARENB;
use crate::common::PIECENB;
use crate::common::COLORNB;
use crate::common::DELTATABLE;
use crate::common::SIGNTABLE;
use crate::common::PROMOTE;
use crate::common::MOVESMAX;
use crate::common::PLYMAX;
use crate::common::BBFULL;
use crate::common::HANDMASK;
use crate::common::FILE1;
use crate::common::FILE9;
use crate::common::IFILENB;
use crate::common::BBFILE;
use crate::common::BBRANK;
use crate::common::BBPAWNLANCECANDROP;
use crate::common::BBKNIGHTCANDROP;
use crate::common::BBOTHERSCANDROP;
use crate::common::BOARDMAXINDEX;
use crate::common::BBREVCOLORPOSITION;
use crate::common::BBKNIGHTMUSTPROMOTE;
use crate::common::BBCOLORPOSITION;
use crate::common::BBDMZ;
use crate::common::FILETABLE;
use crate::map::CommonMap;
use crate::piece::EMPTY;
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
use crate::piece::SETPIECECANPROMOTE0;
use crate::piece::SETPIECECANPROMOTE1;
use crate::piece::SETLONGATTACKPIECES;
use crate::attacks;
use crate::atkop::is_attacked;
use crate::board;
use crate::hash;
use crate::r#move::pack;
use crate::sfen::to_sfen;
use crate::tt;
use crate::attacks::Attacks;
//use crate::map::CommonMap;
use crate::board::Board;
use crate::atkop::is_mate_pawn_drop;
use crate::atkop::attacks_to_piece;
use crate::atkop::is_pinned_on_king;
use crate::direction::ADIREC;
use crate::direction::DIREC_MISC;
use crate::direction::DIREC_FILE_U2D;
use crate::direction::DIREC_RANK_L2R;
use crate::direction::DIREC_DIAG1_U2D;
use crate::direction::DIREC_DIAG2_U2D;

pub fn gen_drop(bt: &mut Board, am: &attacks::Attacks) ->Vec<u32>{
    //let mut move_count:u16 = 0;
    let mut move_vec: Vec<u32> = vec![];
    let local_color = bt.color as usize;
    let mut bb_piece_can_drop:[u128; 8] = [0,0,0,0,0,0,0,0];
    let bb_occupied = bt.bb_occupied[0] | bt.bb_occupied[1];
    let bb_empty = !bb_occupied & BBFULL;
    let mut upc = PAWN as usize;
    if bt.hand[local_color] & HANDMASK[upc] > 0
    {
        for i in FILE1..IFILENB
        {
            let ui = i as usize;
            let mut bb = BBFILE[ui] & bt.bb_piece[local_color][upc];
            if bb != 0
            {
                continue;
            }
            //bb_piece_can_drop[ui] = !bt.bb_piece[local_color][upc] & BBFULL & BBPAWNLANCECANDROP[local_color] & bb_empty & BBFILE[ui];
            bb_piece_can_drop[1] |= !bt.bb_piece[local_color][upc] & BBFULL & BBPAWNLANCECANDROP[local_color] & bb_empty & BBFILE[ui];
            let isq_king = bt.sq_king[local_color ^ 1] as i8;
            let sq = isq_king + DELTATABLE[local_color ^ 1];
            bb = 0;
            let isqnb = SQUARENB as i8;
            if sq >= 0 && sq < isqnb
            {
                let usq = sq as usize;
                bb = bb_piece_can_drop[upc] & am.abb_mask[usq];
                if bt.board[usq] == EMPTY && bb > 0
                {
                    let icolor = local_color as i8;
                    if is_mate_pawn_drop(bt, sq, icolor ^ 1, am) == true
                    {
                        bb_piece_can_drop[upc] ^= am.abb_mask[usq];
                    }
                }
            }
        }
    }
    upc = LANCE as usize;
    bb_piece_can_drop[upc] = BBPAWNLANCECANDROP[local_color] & bb_empty;
    upc = KNIGHT as usize;
    bb_piece_can_drop[upc] = BBKNIGHTCANDROP[local_color] & bb_empty;
    upc = SILVER as usize;
    bb_piece_can_drop[upc] = BBOTHERSCANDROP & bb_empty;
    upc = GOLD as usize;
    bb_piece_can_drop[upc] = BBOTHERSCANDROP & bb_empty;
    upc = BISHOP as usize;
    bb_piece_can_drop[upc] = BBOTHERSCANDROP & bb_empty;
    upc = ROOK as usize;
    bb_piece_can_drop[upc] = BBOTHERSCANDROP & bb_empty;
    for i in PAWN..ROOK+1
    {
        let ui = i as usize;
        if (bt.hand[local_color] & HANDMASK[ui]) > 0
        {
            let mut bb = bb_piece_can_drop[ui];
            while bb > 0
            {
                let sq_from: usize = SQUARENB + ui - 1;
                let sq_to: usize = (BOARDMAXINDEX - bb.trailing_zeros()).try_into().unwrap();
                bb ^= am.abb_mask[sq_to];
                let usq_from = sq_from as u32;
                let usq_to = sq_to as u32;
                let upc2 = i as u32;
                let m = pack(usq_from, usq_to, upc2, 0, 0);
                //let index = move_count as usize;
                //moves[index] = m;
                move_vec.push(m);
                //move_count += 1;
            }
        }
    }
    return move_vec;
}

pub fn gen_nocap(bt: &Board, am: &attacks::Attacks) ->Vec<u32>{
    //let mut move_count:u16 = 0;
    let mut moves: Vec<u32> = vec![];
    let local_color = bt.color as usize;
    let bb_occupied = bt.bb_occupied[0] | bt.bb_occupied[1];
    let bb_empty = !bb_occupied & BBFULL;
    let mut upc = PAWN as usize;
    let mut bb_to:u128 = 0;
    let mut bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        bb_from ^= am.abb_mask[sq_from];
        bb_to = am.abb_piece_attacks[local_color][upc][sq_from] & bb_empty;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            bb_to ^= am.abb_mask[sq_to];
            let mut flag_promo:u32 = 0;
            if BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_to] > 0
            {
                flag_promo = 1;
            }
            let m = pack(usq_from, usq_to, upc2, 0, flag_promo);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    upc = KNIGHT as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        bb_from ^= am.abb_mask[sq_from];
        bb_to = am.abb_piece_attacks[local_color][upc][sq_from] & bb_empty;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            bb_to ^= am.abb_mask[sq_to];
            let bb_can_promote = BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_to];
            if bb_can_promote > 0
            {
                let m = pack(usq_from, usq_to, upc2, 0, 1);
                //let index = move_count as usize;
                //moves[index] = m;
                //move_count += 1;
                moves.push(m);
            }
            if BBKNIGHTMUSTPROMOTE[local_color] & am.abb_mask[sq_to] == 0
            {
                let m = pack(usq_from, usq_to, upc2, 0, 0);
                //let index = move_count as usize;
                //moves[index] = m;
                //move_count += 1;
                moves.push(m);
            }
        }
    }
    upc = SILVER as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        bb_from ^= am.abb_mask[sq_from];
        bb_to = am.abb_piece_attacks[local_color][upc][sq_from] & bb_empty;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            bb_to ^= am.abb_mask[sq_to];
            let bb_can_promote = BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_to];
            if bb_can_promote > 0
            {
                let m = pack(usq_from, usq_to, upc2, 0, 1);
                //let index = move_count as usize;
                //moves[index] = m;
                //move_count += 1;
                moves.push(m);
            }
            let m = pack(usq_from, usq_to, upc2, 0, 0);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
            moves.push(m);
        }
    }
    let piece_list = [GOLD, KING, PRO_PAWN, PRO_LANCE, PRO_KNIGHT, PRO_SILVER];
    for pc in piece_list.iter()
    {
        upc = *pc as usize;
        bb_from = bt.bb_piece[local_color][upc];
        while bb_from > 0
        {
            let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
            let usq_from = sq_from as u32;
            bb_from ^= am.abb_mask[sq_from];
            bb_to = am.abb_piece_attacks[local_color][upc][sq_from] & bb_empty;
            while bb_to > 0
            {
                let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
                let usq_to = sq_to as u32;
                let upc2 = upc as u32;
                bb_to ^= am.abb_mask[sq_to];
                let m = pack(usq_from, usq_to, upc2, 0, 0);
                //let index = move_count as usize;
                //moves[index] = m;
                //move_count += 1;
                moves.push(m);
            }
        }
    }
    upc = LANCE as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        bb_from ^= am.abb_mask[sq_from];
        bb_to = am.abb_lance_attacks[local_color][sq_from][&(am.abb_lance_mask[local_color][sq_from] & bb_occupied)] & bb_empty;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            bb_to ^= am.abb_mask[sq_to];
            let bb_can_promote = BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_to];
            if bb_can_promote > 0
            {
                let m = pack(usq_from, usq_to, upc2, 0, 1);
                //let index = move_count as usize;
                //moves[index] = m;
                //move_count += 1;
                moves.push(m);
            }
            if BBKNIGHTMUSTPROMOTE[local_color] & am.abb_mask[sq_to] == 0
            {
                let m = pack(usq_from, usq_to, upc2, 0, 0);
                //let index = move_count as usize;
                //moves[index] = m;
                //move_count += 1;
                moves.push(m);
            }
        }
    }
    upc = BISHOP as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        bb_from ^= am.abb_mask[sq_from];
        bb_to = am.abb_diagonal_attacks[sq_from][&(am.abb_diagonal_mask[sq_from] & bb_occupied)] & bb_empty;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            bb_to ^= am.abb_mask[sq_to];
            let mut flag_promo:u32 = 0;
            if BBREVCOLORPOSITION[local_color] & (am.abb_mask[sq_from] | am.abb_mask[sq_to]) > 0
            {
                flag_promo = 1;
            }
            let m = pack(usq_from, usq_to, upc2, 0, flag_promo);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
            moves.push(m);
        }
    }
    upc = HORSE as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        bb_from ^= am.abb_mask[sq_from];
        let uking = KING as usize;
        bb_to = (am.abb_diagonal_attacks[sq_from][&(am.abb_diagonal_mask[sq_from] & bb_occupied)] | am.abb_piece_attacks[local_color][uking][sq_from]) & bb_empty;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            bb_to ^= am.abb_mask[sq_to];
            let m = pack(usq_from, usq_to, upc2, 0, 0);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
            moves.push(m);
        }
    }
    upc = ROOK as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        bb_from ^= am.abb_mask[sq_from];
        bb_to = am.abb_cross_attacks[sq_from][&(am.abb_cross_mask[sq_from] & bb_occupied)] & bb_empty;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            bb_to ^= am.abb_mask[sq_to];
            let mut flag_promo:u32 = 0;
            if BBREVCOLORPOSITION[local_color] & (am.abb_mask[sq_from] | am.abb_mask[sq_to]) > 0
            {
                flag_promo = 1;
            }
            let m = pack(usq_from, usq_to, upc2, 0, flag_promo);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
            moves.push(m);
        }
    }
    upc = DRAGON as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        bb_from ^= am.abb_mask[sq_from];
        let uking = KING as usize;
        bb_to = (am.abb_cross_attacks[sq_from][&(am.abb_cross_mask[sq_from] & bb_occupied)] | am.abb_piece_attacks[local_color][uking][sq_from]) & bb_empty;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            bb_to ^= am.abb_mask[sq_to];
            let m = pack(usq_from, usq_to, upc2, 0, 0);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
            moves.push(m);
        }
    }
    return moves;
}

pub fn gen_cap(bt: &Board, am: &attacks::Attacks) ->Vec<u32>{
    //let mut move_count:u16 = 0;
    let mut moves: Vec<u32> = vec![];
    let local_color = bt.color as usize;
    let bb_occupied = bt.bb_occupied[0] | bt.bb_occupied[1];
    let bb_can_cap = bt.bb_occupied[local_color ^ 1];
    let mut upc = PAWN as usize;
    let mut bb_to:u128 = 0;
    let mut bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        bb_from ^= am.abb_mask[sq_from];
        bb_to = am.abb_piece_attacks[local_color][upc][sq_from] & bb_can_cap;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            bb_to ^= am.abb_mask[sq_to];
            let mut flag_promo:u32 = 0;
            if BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_to] > 0
            {
                flag_promo = 1;
            }
            let ucap_pc:u32 = bt.board[sq_to].abs() as u32;
            let m = pack(usq_from, usq_to, upc2, ucap_pc, flag_promo);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
            moves.push(m);
        }
    }
    upc = KNIGHT as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        bb_from ^= am.abb_mask[sq_from];
        bb_to = am.abb_piece_attacks[local_color][upc][sq_from] & bb_can_cap;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            bb_to ^= am.abb_mask[sq_to];
            let bb_can_promote = BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_to];
            let ucap_pc:u32 = bt.board[sq_to].abs() as u32;
            if bb_can_promote > 0
            {
                let m = pack(usq_from, usq_to, upc2, ucap_pc, 1);
                //let index = move_count as usize;
                //moves[index] = m;
                //move_count += 1;
                moves.push(m);
            }
            if BBKNIGHTMUSTPROMOTE[local_color] & am.abb_mask[sq_to] == 0
            {
                let m = pack(usq_from, usq_to, upc2, ucap_pc, 0);
                //let index = move_count as usize;
                //moves[index] = m;
                //move_count += 1;
                moves.push(m);
            }
        }
    }
    upc = SILVER as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        bb_from ^= am.abb_mask[sq_from];
        bb_to = am.abb_piece_attacks[local_color][upc][sq_from] & bb_can_cap;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            bb_to ^= am.abb_mask[sq_to];
            let bb_can_promote = BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_to];
            let ucap_pc:u32 = bt.board[sq_to].abs() as u32;
            if bb_can_promote > 0
            {
                let m = pack(usq_from, usq_to, upc2, ucap_pc, 1);
                //let index = move_count as usize;
                //moves[index] = m;
                //move_count += 1;
                moves.push(m);
            }
            let m = pack(usq_from, usq_to, upc2, ucap_pc, 0);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
            moves.push(m);
        }
    }
    let piece_list = [GOLD, KING, PRO_PAWN, PRO_LANCE, PRO_KNIGHT, PRO_SILVER];
    for pc in piece_list.iter()
    {
        upc = *pc as usize;
        bb_from = bt.bb_piece[local_color][upc];
        while bb_from > 0
        {
            let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
            let usq_from = sq_from as u32;
            bb_from ^= am.abb_mask[sq_from];
            bb_to = am.abb_piece_attacks[local_color][upc][sq_from] & bb_can_cap;
            while bb_to > 0
            {
                let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
                let usq_to = sq_to as u32;
                let upc2 = upc as u32;
                bb_to ^= am.abb_mask[sq_to];
                let ucap_pc:u32 = bt.board[sq_to].abs() as u32;
                let m = pack(usq_from, usq_to, upc2, ucap_pc, 0);
                //let index = move_count as usize;
                //moves[index] = m;
                //move_count += 1;
                moves.push(m);
            }
        }
    }
    upc = LANCE as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        bb_from ^= am.abb_mask[sq_from];
        bb_to = am.abb_lance_attacks[local_color][sq_from][&(am.abb_lance_mask[local_color][sq_from] & bb_occupied)] & bb_can_cap;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            bb_to ^= am.abb_mask[sq_to];
            let bb_can_promote = BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_to];
            let ucap_pc:u32 = bt.board[sq_to].abs() as u32;
            if bb_can_promote > 0
            {
                let m = pack(usq_from, usq_to, upc2, ucap_pc, 1);
                //let index = move_count as usize;
                //moves[index] = m;
                //move_count += 1;
                moves.push(m);
            }
            if BBKNIGHTMUSTPROMOTE[local_color] & am.abb_mask[sq_to] == 0
            {
                let m = pack(usq_from, usq_to, upc2, ucap_pc, 0);
                //let index = move_count as usize;
                //moves[index] = m;
                //move_count += 1;
                moves.push(m);
            }
        }
    }
    upc = BISHOP as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        bb_from ^= am.abb_mask[sq_from];
        bb_to = am.abb_diagonal_attacks[sq_from][&(am.abb_diagonal_mask[sq_from] & bb_occupied)] & bb_can_cap;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            bb_to ^= am.abb_mask[sq_to];
            let mut flag_promo:u32 = 0;
            if BBREVCOLORPOSITION[local_color] & (am.abb_mask[sq_from] | am.abb_mask[sq_to]) > 0
            {
                flag_promo = 1;
            }
            let ucap_pc:u32 = bt.board[sq_to].abs() as u32;
            let m = pack(usq_from, usq_to, upc2, ucap_pc, flag_promo);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
            moves.push(m);
        }
    }
    upc = HORSE as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        bb_from ^= am.abb_mask[sq_from];
        let uking = KING as usize;
        bb_to = (am.abb_diagonal_attacks[sq_from][&(am.abb_diagonal_mask[sq_from] & bb_occupied)] | am.abb_piece_attacks[local_color][uking][sq_from]) & bb_can_cap;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            bb_to ^= am.abb_mask[sq_to];
            let ucap_pc:u32 = bt.board[sq_to].abs() as u32;
            let m = pack(usq_from, usq_to, upc2, ucap_pc, 0);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
            moves.push(m);
        }
    }
    upc = ROOK as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        bb_from ^= am.abb_mask[sq_from];
        bb_to = am.abb_cross_attacks[sq_from][&(am.abb_cross_mask[sq_from] & bb_occupied)] & bb_can_cap;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            bb_to ^= am.abb_mask[sq_to];
            let mut flag_promo:u32 = 0;
            if BBREVCOLORPOSITION[local_color] & (am.abb_mask[sq_from] | am.abb_mask[sq_to]) > 0
            {
                flag_promo = 1;
            }
            let ucap_pc:u32 = bt.board[sq_to].abs() as u32;
            let m = pack(usq_from, usq_to, upc2, ucap_pc, flag_promo);
            //et index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
            moves.push(m);
        }
    }
    upc = DRAGON as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        bb_from ^= am.abb_mask[sq_from];
        let uking = KING as usize;
        bb_to = (am.abb_cross_attacks[sq_from][&(am.abb_cross_mask[sq_from] & bb_occupied)] | am.abb_piece_attacks[local_color][uking][sq_from]) & bb_can_cap;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            bb_to ^= am.abb_mask[sq_to];
            let ucap_pc:u32 = bt.board[sq_to].abs() as u32;
            let m = pack(usq_from, usq_to, upc2, ucap_pc, 0);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
            moves.push(m);
        }
    }
    return moves;
}

pub fn gen_evasion(bt: &mut Board, am: &attacks::Attacks, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB]) ->Vec<u32>{
    //let mut move_count:u16 = 0;
    let mut moves: Vec<u32> = vec![];
    let local_color = bt.color as usize;
    let icolor = local_color as i8;
    let opponent_icolor = icolor ^ 1;
    let bb_occupied = bt.bb_occupied[0] | bt.bb_occupied[1];
    let usq_king:usize = bt.sq_king[local_color] as usize;
    let usq_from = usq_king as u32;
    bt.bb_occupied[local_color] ^= am.abb_mask[usq_king];
    let bb_not_color = !bt.bb_occupied[local_color] & BBFULL;
    let mut upc = KING as usize;
    let mut bb_to = am.abb_piece_attacks[local_color][upc][usq_king] & bb_not_color;
    //println!("bb_occupied_opponent={}", bt.bb_occupied[opponent_icolor as usize]);
    //println!("bb_occupied_self={}", bt.bb_occupied[local_color as usize]);
    //println!("bb_not_color={}", bb_not_color);
    //println!("bb_king_attacks={}", am.abb_piece_attacks[local_color][upc][usq_king]);
    //println!("bb_to={}", bb_to);
    while bb_to > 0
    {
        let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
        let usq_to = sq_to as u32;
        let upc2 = upc as u32;
        let isq = sq_to as i8;
        let temp = is_attacked(bt, isq, icolor, am);
        //println!("temp={}", temp);
        //println!("usq_to={}", usq_to);
        if is_attacked(bt, isq, icolor, am) == 0
        {
            let ucap_pc:u32 = bt.board[sq_to].abs() as u32;
            let m = pack(usq_from, usq_to, upc2, ucap_pc, 0);
            //println!("usq_to={}", usq_to);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
        bb_to ^= am.abb_mask[sq_to];
    }
    bt.bb_occupied[local_color] ^= am.abb_mask[usq_king];
    let iking = usq_king as i8;
    let bb_checker = attacks_to_piece(bt, iking, opponent_icolor, am);
    let checker_num = bb_checker.count_ones();
    if checker_num == 2
    {
        return moves;
    }
    let usq_checker:usize = (BOARDMAXINDEX - bb_checker.trailing_zeros()).try_into().unwrap();
    let isq_checker = usq_checker as i8;
    let mut bb_cap_checker = attacks_to_piece(bt, isq_checker, icolor, am);
    while bb_cap_checker > 0
    {
        let usq:usize = (BOARDMAXINDEX - bb_cap_checker.trailing_zeros()).try_into().unwrap();
        let isq:i8 = usq as i8;
        bb_cap_checker ^= am.abb_mask[usq];
        if usq == usq_king
        {
            continue;
        }
        let ipc = bt.board[usq].abs() as i8;
        let upc = ipc as usize;
        //let idirec = ADIREC[usq_king][usq_checker];
        let idirec = ADIREC[usq][usq_checker];
        let icolor = local_color as i8;
        let mut flag = false;
        if is_pinned_on_king(bt, isq, idirec, icolor, am) == 0
        {
            if SETPIECECANPROMOTE0.contains(&ipc) == true && (am.abb_piece_attacks[local_color][upc][usq] & am.abb_mask[usq_checker]) > 0 && (am.abb_piece_attacks[local_color][upc][usq] & BBREVCOLORPOSITION[local_color]) > 0
            {
                let ufrom = usq as u32;
                let uto = usq_checker as u32;
                let upc2 = upc as u32;
                let ucap_pc:u32 = bt.board[usq_checker].abs() as u32;
                let m = pack(ufrom, uto, upc2, ucap_pc, 1);
                bt.do_move(m, am, ph);
                if is_attacked(bt, usq_king as i8, icolor, am) == 0
                {
                    //let index = move_count as usize;
                    //moves[index] = m;
                    //move_count += 1;
                    moves.push(m);
                }
                bt.undo_move(m, am);
                if ipc == PAWN
                {
                    flag = true;
                }
                //moves.push(m);
                //let index = move_count as usize;
                //moves[index] = m;
                //move_count += 1;
            }
            if SETPIECECANPROMOTE1.contains(&ipc) == true
            {
                if BBREVCOLORPOSITION[local_color] & am.abb_mask[usq] > 0 || BBREVCOLORPOSITION[local_color] & am.abb_mask[usq_checker] > 0
                {
                    let ufrom = usq as u32;
                    let uto = usq_checker as u32;
                    let upc2 = upc as u32;
                    let ucap_pc:u32 = bt.board[usq_checker].abs() as u32;
                    let m = pack(ufrom, uto, upc2, ucap_pc, 1);
                    let isq_king = usq_king as i8;
                    bt.do_move(m, am, ph);
                    if is_attacked(bt, isq_king, icolor, am) == 0
                    {
                        //let index = move_count as usize;
                        //moves[index] = m;
                        //move_count += 1;
                        moves.push(m);
                    }
                    bt.undo_move(m, am);
                    if ipc != SILVER
                    {
                        flag = true;
                    }
                }
            }
            if flag == false
            {
                let ufrom = usq as u32;
                let uto = usq_checker as u32;
                let upc2 = upc as u32;
                let ucap_pc:u32 = bt.board[usq_checker].abs() as u32;
                let m = pack(ufrom, uto, upc2, ucap_pc, 0);
                let isq_king = usq_king as i8;
                bt.do_move(m, am, ph);
                if is_attacked(bt, isq_king, icolor, am) == 0
                {
                    //let index = move_count as usize;
                    //moves[index] = m;
                    //move_count += 1;
                    moves.push(m);
                }
                bt.undo_move(m, am);
            }
        }
    }
    let ichecker = bt.board[usq_checker].abs() as i8;
    if SETLONGATTACKPIECES.contains(&ichecker) == false
    {
        return moves;
    }
    let uking = KING as usize;
    if bb_checker & am.abb_piece_attacks[local_color][uking][usq_king] > 0
    {
        return moves;
    }
    else
    {
        if SETLONGATTACKPIECES.contains(&ichecker) == true
        {
            let mut bb_inter = am.abb_obstacles[usq_king][usq_checker];
            while bb_inter > 0
            {
                let sq_to: usize = (BOARDMAXINDEX - bb_inter.trailing_zeros()).try_into().unwrap();
                //let usq_to = sq_to as u32;
                //let upc2 = upc as u32;
                let isq_to = sq_to as i8;
                bb_inter ^= am.abb_mask[sq_to];
                let mut bb_defender = attacks_to_piece(bt, isq_to, icolor, am);
                while bb_defender > 0
                {
                    let sq_from: usize = (BOARDMAXINDEX - bb_defender.trailing_zeros()).try_into().unwrap();
                    bb_defender ^= am.abb_mask[sq_from];
                    if sq_from == usq_king
                    {
                        continue;
                    }
                    let ipc = bt.board[sq_from].abs() as i8;
                    let upc = ipc as usize;
                    let idirec = ADIREC[usq_king][sq_from];
                    let icolor = local_color as i8;
                    let mut flag = false;
                    let isq_from = sq_from as i8;
                    if idirec == DIREC_MISC || is_pinned_on_king(bt, isq_from, idirec, icolor, am) == 0
                    {
                        if SETPIECECANPROMOTE0.contains(&ipc) == true
                        {
                            if ipc != LANCE && (am.abb_piece_attacks[local_color][upc][sq_from] & BBREVCOLORPOSITION[local_color]) > 0
                            {
                                let ufrom = sq_from as u32;
                                let uto = sq_to as u32;
                                let ucap_pc = bt.board[sq_to].abs() as u32;
                                let upc2 = upc as u32;
                                let m = pack(ufrom, uto, upc2, ucap_pc, 1);
                                //let index = move_count as usize;
                                //moves[index] = m;
                                //move_count += 1;
                                moves.push(m);
                                if ipc == PAWN
                                {
                                    flag = true;
                                }
                            }
                            else if ipc == LANCE
                            {
                                //let bb0 = am.abb_lance_attacks[local_color][sq_from][&(am.abb_lance_mask[local_color][sq_from] & bb_occupied)];
                                //let bb1 = BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_to];
                                if (am.abb_lance_attacks[local_color][sq_from][&(am.abb_lance_mask[local_color][sq_from] & bb_occupied)]) > 0 && (BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_to]) > 0
                                {
                                    let ufrom = sq_from as u32;
                                    let uto = sq_to as u32;
                                    let ucap_pc = bt.board[sq_to].abs() as u32;
                                    let upc2 = upc as u32;
                                    let m = pack(ufrom, uto, upc2, ucap_pc, 1);
                                    //let index = move_count as usize;
                                    //moves[index] = m;
                                    //move_count += 1;
                                    moves.push(m);
                                }
                            }
                        }
                        if SETPIECECANPROMOTE1.contains(&ipc) == true
                        {
                            if (BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_from]) > 0 || (BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_to]) > 0
                            {
                                let ufrom = sq_from as u32;
                                let uto = sq_to as u32;
                                let ucap_pc = bt.board[sq_to].abs() as u32;
                                let upc2 = upc as u32;
                                let m = pack(ufrom, uto, upc2, ucap_pc, 1);
                                //let index = move_count as usize;
                                //moves[index] = m;
                                //move_count += 1;
                                moves.push(m);
                                if ipc != SILVER
                                {
                                    flag = true;
                                }
                            }
                        }
                       if flag == false
                       {
                           if (ipc == KNIGHT || ipc == LANCE) && (BBKNIGHTMUSTPROMOTE[local_color] & am.abb_mask[sq_to]) > 0
                           {
                               continue;
                           }
                           let ufrom = sq_from as u32;
                           let uto = sq_to as u32;
                           let ucap_pc = bt.board[sq_to].abs() as u32;
                           let upc2 = upc as u32;
                           let m = pack(ufrom, uto, upc2, ucap_pc, 0);
                           //let index = move_count as usize;
                           //moves[index] = m;
                           //move_count += 1;
                           moves.push(m);
                       }
                    }
                }
            }
        }
        let bb_empty = am.abb_obstacles[usq_king][usq_checker];
        let mut bb_piece_can_drop:[u128; 8] = [0,0,0,0,0,0,0,0];
        upc = PAWN as usize;
        if bt.hand[local_color] & HANDMASK[upc] > 0
        {
            for i in FILE1..FILE9
            {
                let ui = i as usize;
                let mut bb = BBFILE[ui] & bt.bb_piece[local_color][upc];
                if bb == 0
                {
                    bb = (!bt.bb_piece[local_color][upc] & BBFULL) & BBPAWNLANCECANDROP[local_color] & bb_empty & BBFILE[ui];
                    bb_piece_can_drop[upc] = bb_piece_can_drop[upc] | bb;
                    //bb_piece_can_drop[ui] = !bt.bb_piece[local_color][upc] & BBFULL & BBPAWNLANCECANDROP[local_color] & bb_empty & BBFILE[ui];
                }
                let isq_king = bt.sq_king[local_color ^ 1] as i8;
                let sq = isq_king + DELTATABLE[local_color ^ 1];
                let usq = sq as usize;
                bb = 0;
                let isqnb = SQUARENB as i8;
                if sq >= 0 && sq < isqnb && bt.board[usq] == EMPTY && (bb_piece_can_drop[upc] & am.abb_mask[usq]) != 0
                {
                    //let usq = sq as usize;
                    //bb = bb_piece_can_drop[upc] & am.abb_mask[usq];
                    if bt.board[usq] == EMPTY && bb > 0
                    {
                        if is_mate_pawn_drop(bt, sq, icolor, am) == true
                        {
                            bb_piece_can_drop[upc] ^= am.abb_mask[usq];
                        }
                    }
                }
            }
        }
        upc = LANCE as usize;
        bb_piece_can_drop[upc] = BBPAWNLANCECANDROP[local_color] & bb_empty;
        upc = KNIGHT as usize;
        bb_piece_can_drop[upc] = BBKNIGHTCANDROP[local_color] & bb_empty;
        upc = SILVER as usize;
        bb_piece_can_drop[upc] = BBOTHERSCANDROP & bb_empty;
        upc = GOLD as usize;
        bb_piece_can_drop[upc] = BBOTHERSCANDROP & bb_empty;
        upc = BISHOP as usize;
        bb_piece_can_drop[upc] = BBOTHERSCANDROP & bb_empty;
        upc = ROOK as usize;
        bb_piece_can_drop[upc] = BBOTHERSCANDROP & bb_empty;
        for i in PAWN..ROOK+1
        {
            let ui = i as usize;
            if (bt.hand[local_color] & HANDMASK[ui]) > 0
            {
                let mut bb = bb_piece_can_drop[ui];
                while bb > 0
                {
                    let sq_from: usize = SQUARENB + ui - 1;
                    let sq_to: usize = (BOARDMAXINDEX - bb.trailing_zeros()).try_into().unwrap();
                    bb ^= am.abb_mask[sq_to];
                    let usq_from = sq_from as u32;
                    let usq_to = sq_to as u32;
                    let upc2 = i as u32;
                    let m = pack(usq_from, usq_to, upc2, 0, 0);
                    //let index = move_count as usize;
                    //moves[index] = m;
                    //move_count += 1;
                    moves.push(m);
                }
            }
        }
    }
    return moves;
}

pub fn gen_check(bt: &mut Board, am: &attacks::Attacks) ->Vec<u32>{
    //let mut move_count:u16 = 0;
    let mut moves: Vec<u32> = vec![];
    let local_color = bt.color as usize;
    let local_opponent_color = local_color ^ 1 as usize;
    let isq_opponent_king:i8 = bt.sq_king[local_opponent_color] as i8;
    let usq_opponent_king = bt.sq_king[local_opponent_color] as usize;
    let upc_king = KING as usize;
    let isq_object = isq_opponent_king + DELTATABLE[local_opponent_color];
    let usq_object = isq_object as usize;
    let isq_pawn = isq_opponent_king + (2 * DELTATABLE[local_opponent_color]);
    let usq_pawn = isq_pawn as usize;
    let bb_occupied = bt.bb_occupied[0] | bt.bb_occupied[1];
    let bb_empty = !bb_occupied & BBFULL;
    let bb_move_to = (bt.bb_occupied[local_opponent_color] | bb_empty) & BBFULL;
    let mut bb_to: u128 = 0;
    // generate pawn move
    // generate not promote move
    if isq_pawn >= 0 && usq_pawn < SQUARENB && bt.board[usq_pawn] == (SIGNTABLE[local_opponent_color] * PAWN) && (am.abb_mask[usq_object] & bb_move_to) > 0
    {
        let usq_pawn2 = usq_pawn as u32;
        let usq_object2 = usq_object as u32;
        let upc = PAWN as u32;
        let ucap_pc = bt.board[usq_object].abs() as u32;
        if am.abb_mask[usq_object2 as usize] & BBREVCOLORPOSITION[local_color] == 0 {
            let m = pack(usq_pawn2, usq_object2, upc, ucap_pc, 0);
            moves.push(m);
        }
        //let index = move_count as usize;
        //moves[index] = m;
        //move_count += 1;
    }
    // generate pawn promote move
    let mut upc = PAWN as usize;
    let mut bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        let usq_from2 = sq_from as usize;
        bb_from ^= am.abb_mask[sq_from];
        bb_to = BBREVCOLORPOSITION[local_color] & am.abb_piece_attacks[local_color][upc][usq_from2] & am.abb_piece_attacks[local_opponent_color][upc_king][usq_opponent_king] & bb_move_to;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            bb_to ^= am.abb_mask[sq_to];
            let upc2 = PAWN as u32;
            let ucap_pc = bt.board[usq_to as usize].abs() as u32;
            let m = pack(usq_from, usq_to, upc2, ucap_pc, 1);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    // move pawn and realize discovered check with rook or dragon
    bb_from = am.abb_rank_attacks[usq_opponent_king][&0] & bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        let usq_from2 = sq_from as usize;
        bb_from ^= am.abb_mask[sq_from];
        let urook = ROOK as usize;
        let udragon = DRAGON as usize;
        let bb_rd = bt.bb_piece[local_color][urook] | bt.bb_piece[local_color][udragon];
        let bb_temp = am.abb_rank_attacks[usq_from2][&0] & bb_rd;
        let bb_temp2 = am.abb_piece_attacks[local_color][upc][usq_from2] & bb_move_to;
        if ((bt.bb_piece[local_color][urook] | bt.bb_piece[local_color][udragon]) & am.abb_rank_attacks[usq_from2][&0]) > 0 && (am.abb_piece_attacks[local_color][upc][usq_from2] & bb_move_to) > 0
        {
            let mut flag_promo:u32 = 0;
            if (BBREVCOLORPOSITION[local_color] & am.abb_piece_attacks[local_color][upc][usq_from2]) != 0
            {
                flag_promo = 1;
            }
            let delta = DELTATABLE[local_color];
            let usq_to = usq_from as i8 + delta;
            let upc2 = PAWN as u32;
            let ucap_pc = bt.board[usq_object].abs() as u32;
            let m = pack(usq_from, usq_to as u32, upc2, ucap_pc, flag_promo);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    // move pawn and realize discovered check with bishop or horse
    bb_from = am.abb_diag1_attacks[usq_opponent_king][&0] & bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        let usq_from2 = sq_from as usize;
        bb_from ^= am.abb_mask[sq_from];
        let ubishop = BISHOP as usize;
        let uhorse = HORSE as usize;
        let bb_bh = bt.bb_piece[local_color][ubishop] | bt.bb_piece[local_color][uhorse];
        let bb_temp = am.abb_diag1_attacks[usq_from2][&0] & bb_bh;
        let bb_temp2 = am.abb_piece_attacks[local_color][upc][usq_from2] & bb_move_to;
        if ((bt.bb_piece[local_color][ubishop] | bt.bb_piece[local_color][uhorse]) & am.abb_diag1_attacks[usq_from2][&0]) > 0 && (am.abb_piece_attacks[local_color][upc][usq_from2] & bb_move_to) > 0
        {
            let mut flag_promo:u32 = 0;
            if (BBREVCOLORPOSITION[local_color] & am.abb_piece_attacks[local_color][upc][usq_from2]) != 0
            {
                flag_promo = 1;
            }
            let delta = DELTATABLE[local_color];
            let usq_to = usq_from as i8 + delta;
            let upc2 = PAWN as u32;
            let ucap_pc = bt.board[usq_to as usize].abs() as u32;
            let m = pack(usq_from, usq_to as u32, upc2, ucap_pc, flag_promo);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    bb_from = am.abb_diag2_attacks[usq_opponent_king][&0] & bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        let usq_from2 = sq_from as usize;
        bb_from ^= am.abb_mask[sq_from];
        let ubishop = BISHOP as usize;
        let uhorse = HORSE as usize;
        let bb_bh = bt.bb_piece[local_color][ubishop] | bt.bb_piece[local_color][uhorse];
        let bb_temp = am.abb_diag2_attacks[usq_from2][&0] & bb_bh;
        let bb_temp2 = am.abb_piece_attacks[local_color][upc][usq_from2] & bb_move_to;
        if ((bt.bb_piece[local_color][ubishop] | bt.bb_piece[local_color][uhorse]) & am.abb_diag2_attacks[usq_from2][&0]) > 0 && (am.abb_piece_attacks[local_color][upc][usq_from2] & bb_move_to) > 0
        {
            let mut flag_promo:u32 = 0;
            if (BBREVCOLORPOSITION[local_color] & am.abb_piece_attacks[local_color][upc][usq_from2]) != 0
            {
                flag_promo = 1;
            }
            let delta = DELTATABLE[local_color];
            let usq_to = usq_from as i8 + delta;
            let upc2 = PAWN as u32;
            let ucap_pc = bt.board[usq_to as usize].abs() as u32;
            let m = pack(usq_from, usq_to as u32, upc2, ucap_pc, flag_promo);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    //generate drop pawn
    let mut bb_temp: u128 = 0;
    if isq_object >= 0 && usq_object < SQUARENB
    {
        let uf = FILETABLE[usq_object] as usize;
        bb_temp = BBFILE[uf] & bt.bb_piece[local_color][upc];
    }
    let opponent_icolor = (local_color ^ 1) as i8;
    if bb_temp == 0 && (isq_object >= 0 && usq_object < SQUARENB) && (bt.hand[local_color] & HANDMASK[upc]) > 0 && bt.board[usq_object] == EMPTY && is_mate_pawn_drop(bt, isq_object, opponent_icolor, am) == false
    {
        let usq_object2:u32 = usq_object as u32;
        let upc2 = PAWN as u32;
        let sq_from: u32 = SQUARENB as u32;
        let m = pack(sq_from, usq_object2, upc2, 0, 0);
        moves.push(m);
        //let index = move_count as usize;
        //moves[index] = m;
        //move_count += 1;
    }
    // generate silver move
    upc = SILVER as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        let usq_from2 = sq_from as usize;
        let isq_from = sq_from as i8;
        bb_from ^= am.abb_mask[sq_from];
        let idirec = ADIREC[usq_opponent_king][sq_from];
        let icolor = local_opponent_color as i8;
        bb_to = am.abb_piece_attacks[local_color][upc][sq_from] & am.abb_piece_attacks[local_opponent_color][upc][usq_opponent_king] & bb_move_to;
        if idirec != DIREC_MISC && is_pinned_on_king(bt, isq_from, idirec, icolor, am) != 0
        {
            bb_temp = 0;
            bb_to |= add_behind_attacks(bb_temp, idirec, usq_opponent_king, am) & am.abb_piece_attacks[local_color][upc][sq_from] & bb_move_to;
        }
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            let ucap_pc = bt.board[sq_to].abs() as u32;
            bb_to ^= am.abb_mask[sq_to];
            let m = pack(usq_from, usq_to, upc2, ucap_pc, 0);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    // generate silver promote move
    upc = SILVER as usize;
    let upc_gold = GOLD as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        let usq_from2 = sq_from as usize;
        let isq_from = sq_from as i8;
        bb_from ^= am.abb_mask[sq_from];
        let idirec = ADIREC[usq_opponent_king][sq_from];
        let icolor = local_opponent_color as i8;
        bb_to = am.abb_piece_attacks[local_color][upc][sq_from] & am.abb_piece_attacks[local_opponent_color][upc_gold][usq_opponent_king] & bb_move_to;
        if idirec != DIREC_MISC && is_pinned_on_king(bt, isq_from, idirec, icolor, am) != 0
        {
            bb_temp = 0;
            bb_to |= add_behind_attacks(bb_temp, idirec, usq_opponent_king, am) & am.abb_piece_attacks[local_color][upc][sq_from] & bb_move_to;
        }
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            let ucap_pc = bt.board[sq_to].abs() as u32;
            bb_to ^= am.abb_mask[sq_to];
            if (BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_from]) > 0 || (BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_to]) > 0
            {
                let m = pack(usq_from, usq_to, upc2, ucap_pc, 1);
                moves.push(m);
                //let index = move_count as usize;
                //moves[index] = m;
                //move_count += 1;
            }
        }
    }
    // generate drop silver move
    if bt.hand[local_color] & HANDMASK[upc] > 0
    {
        bb_to = am.abb_piece_attacks[local_opponent_color][upc][usq_opponent_king] & bb_empty;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            let usq_from: u32 = (SQUARENB + upc - 1) as u32;
            bb_to ^= am.abb_mask[sq_to];
            let m = pack(usq_from, usq_to, upc2, 0, 0);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    // generate gold move
    let piece_list = [GOLD, PRO_PAWN, PRO_LANCE, PRO_KNIGHT, PRO_SILVER];
    for pc in piece_list.iter()
    {
        upc = *pc as usize;
        bb_from = bt.bb_piece[local_color][upc];
        while bb_from > 0
        {
            let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
            let usq_from = sq_from as u32;
            let usq_from2 = sq_from as usize;
            let isq_from = sq_from as i8;
            bb_from ^= am.abb_mask[sq_from];
            let idirec = ADIREC[usq_opponent_king][sq_from];
            let icolor = local_opponent_color as i8;
            bb_to = am.abb_piece_attacks[local_color][upc][sq_from] & am.abb_piece_attacks[local_opponent_color][upc][usq_opponent_king] & bb_move_to;
            if idirec != DIREC_MISC && is_pinned_on_king(bt, isq_from, idirec, icolor, am) != 0
            {
                bb_temp = 0;
                bb_to |= add_behind_attacks(bb_temp, idirec, usq_opponent_king, am) & am.abb_piece_attacks[local_color][upc][sq_from] & bb_move_to;
            }
            while bb_to > 0
            {
                let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
                let usq_to = sq_to as u32;
                let upc2 = upc as u32;
                let ucap_pc = bt.board[sq_to].abs() as u32;
                bb_to ^= am.abb_mask[sq_to];
                let m = pack(usq_from, usq_to, upc2, ucap_pc, 0);
                moves.push(m);
                //let index = move_count as usize;
                //moves[index] = m;
                //move_count += 1;
            }
        }
    }
    // generate drop gold move
    upc = GOLD as usize;
    if bt.hand[local_color] & HANDMASK[upc] > 0
    {
        bb_to = am.abb_piece_attacks[local_opponent_color][upc][usq_opponent_king] & bb_empty;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            let usq_from: u32 = (SQUARENB + upc - 1) as u32;
            bb_to ^= am.abb_mask[sq_to];
            let m = pack(usq_from, usq_to, upc2, 0, 0);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    // generate knight move
    upc = KNIGHT as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        let usq_from2 = sq_from as usize;
        let isq_from = sq_from as i8;
        bb_from ^= am.abb_mask[sq_from];
        let idirec = ADIREC[usq_opponent_king][sq_from];
        let icolor = local_opponent_color as i8;
        bb_to = am.abb_piece_attacks[local_color][upc][sq_from] & am.abb_piece_attacks[local_opponent_color][upc][usq_opponent_king] & bb_move_to;
        if idirec != DIREC_MISC && is_pinned_on_king(bt, isq_from, idirec, icolor, am) != 0
        {
            bb_temp = 0;
            bb_to |= add_behind_attacks(bb_temp, idirec, usq_opponent_king, am) & am.abb_piece_attacks[local_color][upc][sq_from] & bb_move_to;
        }
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            let ucap_pc = bt.board[sq_to].abs() as u32;
            bb_to ^= am.abb_mask[sq_to];
            let m = pack(usq_from, usq_to, upc2, ucap_pc, 0);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    // generate knight promote move
    upc = KNIGHT as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        let usq_from2 = sq_from as usize;
        let isq_from = sq_from as i8;
        bb_from ^= am.abb_mask[sq_from];
        let idirec = ADIREC[usq_opponent_king][sq_from];
        let icolor = local_opponent_color as i8;
        bb_to = am.abb_piece_attacks[local_color][upc][sq_from] & am.abb_piece_attacks[local_opponent_color][upc_gold][usq_opponent_king] & bb_move_to;
        if idirec != DIREC_MISC && is_pinned_on_king(bt, isq_from, idirec, icolor, am) != 0
        {
            bb_temp = 0;
            bb_to |= add_behind_attacks(bb_temp, idirec, usq_opponent_king, am) & am.abb_piece_attacks[local_color][upc][sq_from] & bb_move_to;
        }
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            let ucap_pc = bt.board[sq_to].abs() as u32;
            bb_to ^= am.abb_mask[sq_to];
            if (BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_from]) > 0 || (BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_to]) > 0
            {
                let m = pack(usq_from, usq_to, upc2, ucap_pc, 1);
                moves.push(m);
                //let index = move_count as usize;
                //moves[index] = m;
                //move_count += 1;
            }
        }
    }
    // generate drop knight move
    if bt.hand[local_color] & HANDMASK[upc] > 0
    {
        bb_to = am.abb_piece_attacks[local_opponent_color][upc][usq_opponent_king] & bb_empty;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            let usq_from: u32 = (SQUARENB + upc - 1) as u32;
            bb_to ^= am.abb_mask[sq_to];
            let m = pack(usq_from, usq_to, upc2, 0, 0);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    // generate king move
    // This routine generates suicide move.
    let usq_from:u32 = bt.sq_king[local_color] as u32;
    let isq_from:i8 = usq_from as i8;
    let idirec = ADIREC[usq_opponent_king][usq_from as usize];
    //let icolor = opponent_color as i8;
    if idirec != DIREC_MISC && is_pinned_on_king(bt, isq_from, idirec, opponent_icolor, am) > 0
    {
        bb_temp = 0;
        bb_to = add_behind_attacks(bb_temp, idirec, usq_opponent_king, am) & am.abb_piece_attacks[local_color][upc_king][usq_from as usize] & bb_move_to;
        while bb_to > 0 
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc_king2 = upc_king as u32;
            let ucap_pc = bt.board[sq_to].abs() as u32;
            bb_to ^= am.abb_mask[sq_to];
            let m = pack(usq_from, usq_to, upc_king2, ucap_pc, 0);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    // generate lance move
    // lance move must be capture move, except for the case of discovered check
    upc = LANCE as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        let usq_from2 = sq_from as usize;
        let isq_from = sq_from as i8;
        bb_from ^= am.abb_mask[sq_from];
        let idirec = ADIREC[usq_opponent_king][sq_from];
        let icolor = local_opponent_color as i8;
        bb_to = am.abb_lance_attacks[local_color][sq_from][&(am.abb_lance_mask[local_color][sq_from] & bb_occupied)] & (!BBKNIGHTMUSTPROMOTE[local_color] & BBFULL & bt.bb_occupied[local_opponent_color] & bb_move_to);
        let bb_attacks = bb_to;
        bb_to &= am.abb_lance_attacks[local_opponent_color][usq_opponent_king][&(am.abb_lance_mask[local_opponent_color][usq_opponent_king] & bb_occupied)];
        if idirec != DIREC_MISC && is_pinned_on_king(bt, isq_from, idirec, icolor, am) != 0
        {
            bb_temp = bb_attacks | add_behind_attacks(bb_temp, idirec, usq_opponent_king, am);
            bb_to |= bb_temp;
            let u:usize = FILETABLE[usq_from2] as usize;
            if local_color == 0
            {
                bb_to &= BBFILE[u] & (BBRANK[2] | BBRANK[3]);
            }
            else
            {
                bb_to &= BBFILE[u] & (BBRANK[5] | BBRANK[6]);
            }
        }
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            let ucap_pc = bt.board[sq_to].abs() as u32;
            bb_to ^= am.abb_mask[sq_to];
            let m = pack(usq_from, usq_to, upc2, ucap_pc, 0);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }

    // generate lance promote move
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        let usq_from2 = sq_from as usize;
        let isq_from = sq_from as i8;
        bb_from ^= am.abb_mask[sq_from];
        let idirec = ADIREC[usq_opponent_king][sq_from];
        let icolor = local_opponent_color as i8;
        bb_to = am.abb_lance_attacks[local_color][sq_from][&(am.abb_lance_mask[local_color][sq_from] & bb_occupied)];
        let bb_attacks = bb_to;
        bb_to &= BBREVCOLORPOSITION[local_color] & BBFULL & am.abb_piece_attacks[local_opponent_color][upc_gold][usq_opponent_king] & bb_move_to;
        bb_to &= am.abb_lance_attacks[local_opponent_color][usq_opponent_king][&(am.abb_lance_mask[local_opponent_color][usq_opponent_king] & bb_occupied)];
        if idirec != DIREC_MISC && is_pinned_on_king(bt, isq_from, idirec, icolor, am) != 0
        {
            bb_temp = bb_attacks & add_behind_attacks(bb_temp, idirec, usq_opponent_king, am);
            bb_to |= bb_temp;
            bb_to &= BBCOLORPOSITION[0] | BBCOLORPOSITION[1];
        }
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            let ucap_pc = bt.board[sq_to].abs() as u32;
            bb_to ^= am.abb_mask[sq_to];
            let m = pack(usq_from, usq_to, upc2, ucap_pc, 1);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    // generate drop lance move
    if bt.hand[local_color] & HANDMASK[upc] > 0
    {
        bb_to = am.abb_lance_attacks[local_opponent_color][usq_opponent_king][&(am.abb_lance_mask[local_opponent_color][usq_opponent_king] & bb_occupied)] & bb_empty;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            let usq_from: u32 = (SQUARENB + upc - 1) as u32;
            bb_to ^= am.abb_mask[sq_to];
            let m = pack(usq_from, usq_to, upc2, 0, 0);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    // generate rook move
    upc = ROOK as usize;
    bb_from = bt.bb_piece[local_color][upc] & (BBCOLORPOSITION[local_color] | BBDMZ);
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        let usq_from2 = sq_from as usize;
        let isq_from = sq_from as i8;
        bb_from ^= am.abb_mask[sq_from];
        bb_to = am.abb_cross_attacks[sq_from][&(am.abb_cross_mask[sq_from] & bb_occupied)];
        let bb_attacks = bb_to;
        bb_to &= bb_move_to;
        let idirec = ADIREC[usq_opponent_king][sq_from];
        let icolor = local_opponent_color as i8;
        bb_to &= am.abb_cross_attacks[usq_opponent_king][&(am.abb_cross_mask[usq_opponent_king] & bb_occupied)];
        bb_to &= BBCOLORPOSITION[local_color] | BBDMZ;
        if idirec != DIREC_MISC && is_pinned_on_king(bt, isq_from, idirec, icolor, am) != 0
        {
            bb_temp = bb_attacks & add_behind_attacks(bb_temp, idirec, usq_opponent_king, am);
            bb_to |= bb_temp;
            bb_to &= BBCOLORPOSITION[local_color] | BBDMZ;
        }
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            let ucap_pc = bt.board[sq_to].abs() as u32;
            bb_to ^= am.abb_mask[sq_to];
            let m = pack(usq_from, usq_to, upc2, ucap_pc, 0);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    // generate rook promote move
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        let usq_from2 = sq_from as usize;
        let isq_from = sq_from as i8;
        bb_from ^= am.abb_mask[sq_from];
        bb_to = am.abb_cross_attacks[sq_from][&(am.abb_cross_mask[sq_from] & bb_occupied)];
        let bb_attacks = bb_to;
        bb_to &= bb_move_to;
        let idirec = ADIREC[usq_opponent_king][sq_from];
        let icolor = local_opponent_color as i8;
        bb_to &= am.abb_cross_attacks[usq_opponent_king][&(am.abb_cross_mask[usq_opponent_king] & bb_occupied)] | am.abb_piece_attacks[local_opponent_color][upc_king][usq_opponent_king];
        if idirec != DIREC_MISC && is_pinned_on_king(bt, isq_from, idirec, icolor, am) != 0
        {
            bb_temp = bb_attacks & add_behind_attacks(bb_temp, idirec, usq_opponent_king, am);
            bb_to |= bb_temp;
        }
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            let ucap_pc = bt.board[sq_to].abs() as u32;
            bb_to ^= am.abb_mask[sq_to];
            if am.abb_mask[sq_from as usize] & BBREVCOLORPOSITION[local_color] > 0 || am.abb_mask[sq_to as usize] & BBREVCOLORPOSITION[local_color] > 0
            {
                let m = pack(usq_from, usq_to, upc2, ucap_pc, 1);
                moves.push(m);
            }
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    // generate drop rook move
    if bt.hand[local_color] & HANDMASK[upc] > 0
    {
        bb_to = am.abb_cross_attacks[usq_opponent_king][&(am.abb_cross_mask[usq_opponent_king] & bb_occupied)] & bb_empty;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            let usq_from: u32 = (SQUARENB + upc - 1) as u32;
            bb_to ^= am.abb_mask[sq_to];
            let m = pack(usq_from, usq_to, upc2, 0, 0);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    // generate bishop move
    upc = BISHOP as usize;
    bb_from = bt.bb_piece[local_color][upc] & (BBCOLORPOSITION[local_color] | BBDMZ);
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        let usq_from2 = sq_from as usize;
        let isq_from = sq_from as i8;
        bb_from ^= am.abb_mask[sq_from];
        let mut bb_to = am.abb_diagonal_attacks[sq_from][&(am.abb_diagonal_mask[sq_from] & bb_occupied)];
        let bb_attacks = bb_to;
        bb_to &= bb_move_to;
        let idirec = ADIREC[usq_opponent_king][sq_from];
        let icolor = local_opponent_color as i8;
        bb_to &= am.abb_diagonal_attacks[usq_opponent_king][&(am.abb_diagonal_mask[usq_opponent_king] & bb_occupied)];
        bb_to &= BBCOLORPOSITION[local_color] | BBDMZ;
        if idirec != DIREC_MISC && is_pinned_on_king(bt, isq_from, idirec, icolor, am) != 0
        {
            bb_temp = 0;
            bb_to |= bb_attacks & add_behind_attacks(bb_temp, idirec, usq_opponent_king, am);
            bb_to &= BBCOLORPOSITION[local_color] | BBDMZ;
        }
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            let ucap_pc = bt.board[sq_to].abs() as u32;
            bb_to ^= am.abb_mask[sq_to];
            let m = pack(usq_from, usq_to, upc2, ucap_pc, 0);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    // generate bishop promote move
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        let usq_from2 = sq_from as usize;
        let isq_from = sq_from as i8;
        bb_from ^= am.abb_mask[sq_from];
        bb_to = am.abb_diagonal_attacks[sq_from][&(am.abb_diagonal_mask[sq_from] & bb_occupied)];
        let bb_attacks = bb_to;
        bb_to &= bb_move_to;
        let idirec = ADIREC[usq_opponent_king][sq_from];
        let icolor = local_opponent_color as i8;
        bb_to &= am.abb_diagonal_attacks[usq_opponent_king][&(am.abb_diagonal_mask[usq_opponent_king] & bb_occupied)] | am.abb_piece_attacks[local_opponent_color][upc_king][usq_opponent_king];
        if idirec != DIREC_MISC && is_pinned_on_king(bt, isq_from, idirec, icolor, am) != 0
        {
            bb_temp = 0;
            bb_to |= bb_attacks & add_behind_attacks(bb_temp, idirec, usq_opponent_king, am);
        }
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            let ucap_pc = bt.board[sq_to].abs() as u32;
            bb_to ^= am.abb_mask[sq_to];
            if am.abb_mask[sq_from as usize] & BBREVCOLORPOSITION[local_color] > 0 || am.abb_mask[sq_to as usize] & BBREVCOLORPOSITION[local_color] > 0
            {
                let m = pack(usq_from, usq_to, upc2, ucap_pc, 1);
                moves.push(m);
            }
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    // generate drop bishop move
    if bt.hand[local_color] & HANDMASK[upc] > 0
    {
        bb_to = am.abb_diagonal_attacks[usq_opponent_king][&(am.abb_diagonal_mask[usq_opponent_king] & bb_occupied)] & bb_empty;
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            let usq_from: u32 = (SQUARENB + upc - 1) as u32;
            bb_to ^= am.abb_mask[sq_to];
            let m = pack(usq_from, usq_to, upc2, 0, 0);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    // generate dragon move
    upc = DRAGON as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        let isq_from = sq_from as i8;
        bb_from ^= am.abb_mask[sq_from];
        bb_to = am.abb_cross_attacks[sq_from][&(am.abb_cross_mask[sq_from] & bb_occupied)] | am.abb_piece_attacks[local_color][upc_king][sq_from];
        let bb_attacks = bb_to;
        bb_to &= bb_move_to;
        let idirec = ADIREC[usq_opponent_king][sq_from];
        let icolor = local_opponent_color as i8;
        bb_to &= am.abb_cross_attacks[usq_opponent_king][&(am.abb_cross_mask[usq_opponent_king] & bb_occupied)] | am.abb_piece_attacks[local_color][upc_king][usq_opponent_king];
        if idirec != DIREC_MISC && is_pinned_on_king(bt, isq_from, idirec, icolor, am) != 0
        {
            bb_temp = 0;
            bb_to |= bb_attacks & add_behind_attacks(bb_temp, idirec, usq_opponent_king, am);
        }
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            let ucap_pc = bt.board[sq_to].abs() as u32;
            bb_to ^= am.abb_mask[sq_to];
            let m = pack(usq_from, usq_to, upc2, ucap_pc, 0);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    // generate horse move
    upc = HORSE as usize;
    bb_from = bt.bb_piece[local_color][upc];
    while bb_from > 0
    {
        let sq_from: usize = (BOARDMAXINDEX - bb_from.trailing_zeros()).try_into().unwrap();
        let usq_from = sq_from as u32;
        //let usq_from2 = sq_from as usize;
        let isq_from = sq_from as i8;
        bb_from ^= am.abb_mask[sq_from];
        bb_to = am.abb_diagonal_attacks[sq_from][&(am.abb_diagonal_mask[sq_from] & bb_occupied)] | am.abb_piece_attacks[local_color][upc_king][sq_from];
        let bb_attacks = bb_to;
        bb_to &= bb_move_to;
        let idirec = ADIREC[usq_opponent_king][sq_from];
        let icolor = local_opponent_color as i8;
        bb_temp = am.abb_diagonal_attacks[usq_opponent_king][&(am.abb_diagonal_mask[usq_opponent_king] & bb_occupied)] | am.abb_piece_attacks[local_color][upc_king][usq_from as usize];
        bb_to &= am.abb_diagonal_attacks[usq_opponent_king][&(am.abb_diagonal_mask[usq_opponent_king] & bb_occupied)] | am.abb_piece_attacks[local_color][upc_king][usq_opponent_king];
        if idirec != DIREC_MISC && is_pinned_on_king(bt, isq_from, idirec, icolor, am) != 0
        {
            bb_temp = 0;
            bb_to |= bb_attacks & add_behind_attacks(bb_temp, idirec, usq_opponent_king, am);
        }
        while bb_to > 0
        {
            let sq_to: usize = (BOARDMAXINDEX - bb_to.trailing_zeros()).try_into().unwrap();
            let usq_to = sq_to as u32;
            let upc2 = upc as u32;
            let ucap_pc = bt.board[sq_to].abs() as u32;
            bb_to ^= am.abb_mask[sq_to];
            let m = pack(usq_from, usq_to, upc2, ucap_pc, 0);
            moves.push(m);
            //let index = move_count as usize;
            //moves[index] = m;
            //move_count += 1;
        }
    }
    return moves;
}

fn add_behind_attacks(bb: u128, idirec: i8, uk: usize, am: &attacks::Attacks) ->u128{
    let bb_temp:u128 = 0;
    let abs_idirec = idirec.abs() as i8;
    let bb_ret:u128 = match abs_idirec {
    DIREC_FILE_U2D => {
        return (!am.abb_file_attacks[uk][&0] & BBFULL)|bb;
    },
    DIREC_RANK_L2R => {
        return (!am.abb_rank_attacks[uk][&0] & BBFULL)|bb;
    },
    DIREC_DIAG1_U2D => {
        return (!am.abb_diag1_attacks[uk][&0] & BBFULL)|bb;
    },
    DIREC_DIAG2_U2D => {
        return (!am.abb_diag2_attacks[uk][&0] & BBFULL)|bb;
    },
    _ => { return 0; }
    };
    //bb_temp = BBFULL & !bb_temp; 
    return bb_temp | bb;
}