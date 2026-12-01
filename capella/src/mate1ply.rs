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
use crate::piece::SETLONGPIECES;
use crate::piece::SETLONGPIECES2;
use crate::piece::SETGOLDSILVER;
use crate::piece::SETSHORTPIECES;
use crate::attacks;
use crate::atkop::is_attacked;
use crate::board;
use crate::hash;
use crate::r#move::pack;
use crate::tt;
use crate::attacks::Attacks;
//use crate::map::CommonMap;
use crate::board::Board;
use crate::atkop::is_mate_pawn_drop;
use crate::atkop::attacks_to_piece;
use crate::atkop::attacks_to_long_piece;
use crate::atkop::is_pinned_on_king;
use crate::atkop::is_discover_king;
use crate::atkop::is_discover_king2;
use crate::direction::ADIREC;
use crate::direction::DIREC_MISC;
use crate::direction::DIREC_FILE_U2D;
use crate::direction::DIREC_RANK_L2R;
use crate::direction::DIREC_DIAG1_U2D;
use crate::direction::DIREC_DIAG2_U2D;
use crate::BTreeMap;
use crate::piecetable;

pub fn is_mate_in_1ply(bt: &mut Board, am: &attacks::Attacks, pctbl: &[BTreeMap<i8, Vec<i8>>; 2]) ->u32{
    let local_color = bt.color as usize;
    let icolor = bt.color as i8;
    let mut mate_move:u32 = 0;
    let null_move:u32 = 0;
    let mut bb_can_escape:u128 = 0;
    let mut bb_opp_king_attacks:u128 = 0;
    let mut bb_myside_attacks:u128 = 0;
    let mut bb_enemy_attacks:u128 = 0;
    let mut bb:u128 = 0;
    let mut sq_can_check_by_drop:[i8; 8] = [0,0,0,0,0,0,0,0];
    let mut sq_can_check_by_move:[i8; 8] = [0,0,0,0,0,0,0,0];
    let mut pos_array:[i8; 10] = [0,0,0,0,0,0,0,0,0,0];
    let mut pc_array:[i8; 10] = [0,0,0,0,0,0,0,0,0,0];
    let mut sq_can_escape:[i8; 10] = [0,0,0,0,0,0,0,0,0,0];
    let mut sq_to = 0;
    let mut cnt_pos:i8 = 0;
    let mut cnt_pc:i8 = 0;
    let mut cnt_d:i8 = 0;
    let mut cnt_m:i8 = 0;
    let mut cnt_e:i8 = 0;
    let mut idirec:i8 = 0;
    let mut pc:i8 = 0;
    let mut flag_promo:u32 = 0;
    let mut pos:i8 = 0;
    let mut myside_attacks_count:i8 = 0;
    let mut flag = false;
    let opponent_icolor = icolor ^ 1;
    let local_opponent_color = opponent_icolor as usize;
    let usq_opponent_king = bt.sq_king[local_opponent_color] as usize;
    bb_can_escape = BBFULL & !bt.bb_occupied[local_opponent_color];
    let hand = bt.hand[local_color];
    let upc_king = KING as usize;
    bb_opp_king_attacks = am.abb_piece_attacks[local_opponent_color][upc_king][usq_opponent_king];
    while bb_opp_king_attacks > 0
    {
        sq_to = (BOARDMAXINDEX - bb_opp_king_attacks.trailing_zeros()).try_into().unwrap();
        let isq_to = sq_to as i8;
        bb_opp_king_attacks ^= am.abb_mask[sq_to];
        bb_myside_attacks = attacks_to_piece(bt, isq_to, opponent_icolor, am);
        myside_attacks_count = bb_myside_attacks.count_ones() as i8;
        flag = false;
        if myside_attacks_count >= 2 && bt.board[sq_to] == EMPTY
        {
            //If there are attacks from opponent pieces except king, opponents can capture the checker.
            flag = true;
        }
        if (bb_can_escape & am.abb_mask[sq_to]) > 0
        {
            // If there are attacks from your pieces, you maybe generate escape move.
            if is_attacked(bt, isq_to, opponent_icolor, am) == 0
            {
                let ucnt_e = cnt_e as usize;
                sq_can_escape[ucnt_e] = isq_to;
                cnt_e += 1;
            }
        }
        if bt.board[sq_to] == EMPTY && flag == false
        {
            let ucnt_d = cnt_d as usize;
            sq_can_check_by_drop[ucnt_d] = isq_to;
            cnt_d += 1;
        }
        bb_enemy_attacks = is_attacked(bt, isq_to, opponent_icolor, am);
        if bt.board[sq_to] != EMPTY && (bt.bb_occupied[local_opponent_color] & am.abb_mask[sq_to]) > 0 && bb_enemy_attacks > 0
        {
            let ucnt_m = cnt_m as usize;
            sq_can_check_by_move[ucnt_m] = isq_to;
            cnt_m += 1;
        }
        if myside_attacks_count < 2 && bt.board[sq_to] == EMPTY && bb_enemy_attacks > 0
        {
            let ucnt_m = cnt_m as usize;
            sq_can_check_by_move[ucnt_m] = isq_to;
            cnt_m += 1;
        }
    }
    //let mut i = 0;
    for i in 0..cnt_d
    {
        sq_to = sq_can_check_by_drop[i as usize] as usize;
        idirec = ADIREC[sq_to][usq_opponent_king];
        let pt = &pctbl[local_opponent_color];
        bb = attacks_to_piece(bt, sq_can_check_by_drop[i as usize], opponent_icolor, am);
        cnt_pos = 0;
        cnt_pc = 0;
        while bb > 0
        {
            let upos: usize = (BOARDMAXINDEX - bb.trailing_zeros()).try_into().unwrap();
            bb ^= am.abb_mask[upos];
            let ucnt_pos = cnt_pos as usize;
            let ucnt_pc = cnt_pc as usize;
            pos_array[ucnt_pos] = pos;
            pc_array[ucnt_pc] = bt.board[upos];
            cnt_pos += 1;
            cnt_pc += 1;
        }
        let pcs = &pt[&idirec];
        if hand > 0
        {
            for j in 0..pcs.len()-1
            {
                
                let pc = pcs[j];
                if pc > ROOK
                {
                    break;
                }
                let upc = pc as usize;
                if pc != PAWN && (hand & HANDMASK[upc]) > 0
                {
                    if cnt_e == 0
                    {
                        let uupc = pc as u32;
                        let usq_nb = SQUARENB as u32;
                        let usq_to = sq_to as u32;
                        let upc = pc as u32;
                        mate_move = pack(uupc + usq_nb - 1, usq_to, upc, 0, 0);
                        return mate_move;
                    }
                    let mut counter = 0;
                    let mut mate_flag = true;
                    for k in 0..cnt_e
                    {
                        //let uk = k as usize;
                        let sq_object = sq_can_escape[k as usize] as usize;
                        if sq_to == sq_object
                        {
                            counter += 1;
                        }
                        if !is_can_escape(bt, am, local_color, sq_to as i8, pc, usq_opponent_king, sq_object as usize, false) && !is_can_capture(bt, am, local_color, local_opponent_color, sq_to as i8, true, -1, pc){
                            counter += 1;
                        }
                        else {
                            mate_flag = false;
                        }
                    }
                    if counter == cnt_e && mate_flag {
                        mate_move = pack(pc as u32 + SQUARENB as u32 - 1, sq_to as u32, pc as u32, 0, 0);
                        return mate_move;
                    }
                }
            }
        }
    }
    for i in 0..cnt_m
    //for v in sq_can_check_by_move
    {
        let ui = i as usize;
        sq_to = sq_can_check_by_move[ui] as usize;
        //let sq_to = v;
        idirec = ADIREC[sq_to as usize][usq_opponent_king];
        let pt = &pctbl[local_opponent_color];
        bb = attacks_to_piece(bt, sq_to as i8, icolor, am);
        let attacks_count = bb.count_ones();
        if attacks_count < 2 && bb > 0 {
            pos = (BOARDMAXINDEX - bb.trailing_zeros()).try_into().unwrap();
            let mut bb2 = attacks_to_long_piece(bt, pos as i8, icolor, am);
            while bb2 > 0 {
                let sq2 = BOARDMAXINDEX - bb2.trailing_zeros();
                bb2 ^= am.abb_mask[sq2 as usize];
                let idirec2 = ADIREC[sq2 as usize][usq_opponent_king];
                if idirec == idirec2 {
                    if cnt_e == 0 {
                        if !is_can_capture(bt, am, local_color, local_opponent_color, sq_to as i8, false, pos as i8, bt.board[sq_to as usize].abs()) {
                            mate_move = pack(pos as u32, sq_to as u32, bt.board[pos as usize].abs() as u32, bt.board[sq_to as usize].abs() as u32, 0);
                            return mate_move;
                        }
                    }
                    else if cnt_e == 1 {
                        let sq3 = sq_can_escape[0];
                        let idirec3 = ADIREC[sq3 as usize][usq_opponent_king];
                        if !is_can_capture(bt, am, local_color, local_opponent_color, sq_to as i8, false, pos as i8, bt.board[sq_to as usize].abs()) {
                            if idirec.abs() == idirec3.abs() {
                                if idirec.abs() == DIREC_FILE_U2D {
                                    if bt.board[pos as usize].abs() == LANCE || bt.board[pos as usize].abs() == ROOK || bt.board[pos as usize].abs() == DRAGON {
                                        mate_move = pack(pos as u32, sq_to as u32, bt.board[pos as usize].abs() as u32, bt.board[sq_to as usize].abs() as u32, 0);
                                        return mate_move;
                                    }
                                }
                                else if idirec.abs() == DIREC_RANK_L2R {
                                    if bt.board[pos as usize].abs() == ROOK || bt.board[pos as usize].abs() == DRAGON {
                                        mate_move = pack(pos as u32, sq_to as u32, bt.board[pos as usize].abs() as u32, bt.board[sq_to as usize].abs() as u32, 0);
                                        return mate_move;
                                    }
                                }
                                else if idirec.abs() == DIREC_DIAG1_U2D || idirec.abs() == DIREC_DIAG2_U2D {
                                    mate_move = pack(pos as u32, sq_to as u32, bt.board[pos as usize].abs() as u32, bt.board[sq_to as usize].abs() as u32, 0);
                                    return mate_move;
                                }
                            }
                        }
                    }
                }
                else {
                    if cnt_e == 0 && (am.abb_piece_attacks[local_color][GOLD as usize][sq_to as usize] & am.abb_piece_attacks[local_opponent_color][KING as usize][usq_opponent_king]) > 0 && (am.abb_mask[sq_to as usize] & BBCOLORPOSITION[local_opponent_color]) > 0 {
                        let bb_myside_attacks = attacks_to_piece(bt, sq_to as i8, opponent_icolor, am);
                        let myside_attacks_count = bb_myside_attacks.count_ones();
                        let idirec3 = ADIREC[pos as usize][bt.sq_king[local_color] as usize];
                        bt.bb_occupied[local_color] ^= am.abb_mask[pos as usize];
                        let bb = is_pinned_on_king(bt, pos as i8, idirec3, icolor, am);
                        bt.bb_occupied[local_color] ^= am.abb_mask[pos as usize];
                        if myside_attacks_count < 2 && bb == 0 {
                            mate_move = pack(pos as u32, sq_to as u32, bt.board[pos as usize].abs() as u32, bt.board[sq_to as usize].abs() as u32, 1);
                            return mate_move;
                        }
                    }
                }
            }
            continue;
        }
        cnt_pos = 0;
        cnt_pc = 0;
        while bb > 0 {
            pos = (BOARDMAXINDEX - bb.trailing_zeros()).try_into().unwrap();
            bb ^= am.abb_mask[pos as usize];
            pos_array[cnt_pos as usize] = pos;
            pc_array[cnt_pc as usize] = bt.board[pos as usize];
            cnt_pos += 1;
            cnt_pc += 1;
        }
        let pcs = &pt[&idirec];
        //let pcs = pt[&(idirec as i8)].clone();
        if cnt_pos == 0 {
           // This maybe not make sense.
            continue;
        }
        let mut index = 0;
        while index < cnt_pos {
            pos = pos_array[index as usize];
            pc = pc_array[index as usize];
            if pc < 0 {
                pc = -pc
            }
            if pc == KING {
                index += 1;
                continue;
            }
            idirec = ADIREC[pos as usize][usq_opponent_king];
            bt.bb_piece[local_color][pc as usize] ^= am.abb_mask[pos as usize];
            bt.bb_occupied[local_color] ^= am.abb_mask[pos as usize];
            if is_discover_king2(bt, pos as i8, sq_to as i8, icolor, am) == true {
                index += 1;
                continue;
            }
            bt.bb_piece[local_color][pc as usize] ^= am.abb_mask[pos as usize];
            bt.bb_occupied[local_color] ^= am.abb_mask[pos as usize];
            if pcs.contains(&pc) {
                if SETLONGPIECES2.contains(&pc) {
                    if cnt_e == 0 {
                        if SETLONGPIECES.contains(&pc) && !is_can_capture(bt, am, local_color, local_opponent_color, sq_to as i8, false, pos as i8, pc as i8) {
                            if (am.abb_mask[sq_to as usize] & BBCOLORPOSITION[local_opponent_color]) > 0 {
                                flag_promo = 1;
                            }
                            else{
                                flag_promo = 0;
                            }
                            mate_move = pack(pos as u32, sq_to as u32, pc as u32, bt.board[sq_to as usize].abs() as u32, flag_promo);
                            return mate_move;
                        }
                    }
                    flag = false;
                    for j in 0..cnt_e
                    {
                        let sq_object = sq_can_escape[j as usize];
                        if sq_to as i8 == sq_object {
                            continue;
                        }
                        if !is_can_escape(bt, am, local_color, sq_to as i8, pc, usq_opponent_king, sq_object as usize, false) && !is_can_capture(bt, am, local_color, local_opponent_color, sq_to as i8, false, pos as i8, pc as i8) {
                            if am.abb_mask[pos as usize] & BBCOLORPOSITION[local_opponent_color] > 0 {
                                flag_promo = 1;
                            }
                            else {
                                flag_promo = 0;
                            }
                            mate_move = pack(pos as u32, sq_to as u32, pc as u32, bt.board[sq_to as usize].abs() as u32, flag_promo);
                            flag = true;
                        }
                        else {
                            flag = false;
                            mate_move =0;
                            break;
                        }
                    }
                    if flag && mate_move != 0 {
                        return mate_move;
                    }
                }
                else if pc == DRAGON || pc == HORSE {
                    if cnt_e == 0
                    {
                        if !is_can_capture(bt, am, local_color, local_opponent_color, sq_to as i8, false, pos as i8, pc as i8) {
                            mate_move = pack(pos as u32, sq_to as u32, pc as u32, bt.board[sq_to as usize].abs() as u32, 0);
                            return mate_move;
                        }
                    }
                    flag = false;
                    for j in 0..cnt_e
                    {
                        let sq_object = sq_can_escape[j as usize];
                        if sq_to as i8 == sq_object {
                            continue;
                        }
                        if !is_can_escape(bt, am, local_color, sq_to as i8, pc, usq_opponent_king, sq_object as usize, false) && !is_can_capture(bt, am, local_color, local_opponent_color, sq_to as i8, false, pos as i8, pc as i8){
                            mate_move = pack(pos as u32, sq_to as u32, pc as u32, bt.board[sq_to as usize].abs() as u32, 0);
                            flag = true;
                        }
                        else {
                            flag = false;
                            mate_move = 0;
                            break;
                        }
                    }
                    if flag && mate_move != 0 {
                        return mate_move;
                    }
                }
                else {
                    if SETGOLDSILVER.contains(&pc) {
                        if cnt_e == 0
                        {
                            if !is_can_capture(bt, am, local_color, local_opponent_color, sq_to as i8, false, pos as i8, pc as i8) {
                                mate_move = pack(pos as u32, sq_to as u32, pc as u32, bt.board[sq_to as usize].abs() as u32, 0);
                                return mate_move;
                            }
                        }
                        flag = false;
                        for j in 0..cnt_e
                        {
                            let sq_object = sq_can_escape[j as usize];
                            if sq_to as i8 == sq_object {
                                continue;
                            }
                            if !is_can_escape(bt, am, local_color, sq_to as i8, pc, usq_opponent_king, sq_object as usize, false) && !is_can_capture(bt, am, local_color, local_opponent_color, sq_to as i8, false, pos as i8, pc as i8){
                                mate_move = pack(pos as u32, sq_to as u32, pc as u32, bt.board[sq_to as usize].abs() as u32, 0);
                                flag = true;
                            }
                            else {
                                flag = false;
                                mate_move = 0;
                                break;
                            }
                        }
                        if flag && mate_move != 0 {
                            return mate_move;
                        }
                        break;
                    }
                }
                // In this case, it may generate lance or pawn move which is not promoted.
                // This is a bit speedy than generate promote move.
            }
            if pc > ROOK {
                index += 1;
                continue;
            }
            let pc_promote = pc + (PROMOTE as i8);
            // knight promote move
            // Knight cannnot mate opponent king from neighbour 8 Square.
            if pcs.contains(&pc_promote) && pc == KNIGHT && (BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_to as usize]) > 0 {
                if cnt_e == 0 {
                    if !is_can_capture(bt, am, local_color, local_opponent_color, sq_to as i8, false, pos as i8, pc as i8) {
                        mate_move = pack(pos as u32, sq_to as u32, pc as u32, bt.board[sq_to as usize].abs() as u32, 1);
                        return mate_move;
                    }
                }
                flag = false;
                for j in 0..cnt_e
                {
                    let sq_object = sq_can_escape[j as usize];
                    if sq_to as i8 == sq_object {
                        continue;
                    }
                    if !is_can_escape(bt, am, local_color, sq_to as i8, pc, usq_opponent_king, sq_object as usize, true) && !is_can_capture(bt, am, local_color, local_opponent_color, sq_to as i8, false, pos as i8, pc as i8){
                        mate_move = pack(pos as u32, sq_to as u32, pc as u32, bt.board[sq_to as usize].abs() as u32, 1);
                        flag = true;
                    }
                    else {
                        flag = false;
                        mate_move = 0;
                        break;
                    }
                }
                if flag && mate_move != 0 {
                    return mate_move;
                }
            }
            // lance promote move or pawn promote move
            if pcs.contains(&pc_promote) && SETSHORTPIECES.contains(&pc)  && (BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_to as usize]) > 0 {
                if cnt_e == 0 {
                    if !is_can_capture(bt, am, local_color, local_opponent_color, sq_to as i8, false, pos as i8, pc as i8) && (am.abb_piece_attacks[local_color][GOLD as usize][sq_to as usize] & am.abb_mask[usq_opponent_king]) > 0 {
                        mate_move = pack(pos as u32, sq_to as u32, pc as u32, bt.board[sq_to as usize].abs() as u32, 1);
                        return mate_move;
                    }
                }
                flag = false;
                for j in 0..cnt_e
                {
                    let sq_object = sq_can_escape[j as usize];
                    if sq_to as i8 == sq_object {
                        continue;
                    }
                    if !is_can_escape(bt, am, local_color, sq_to as i8, pc, usq_opponent_king, sq_object as usize, true) && !is_can_capture(bt, am, local_color, local_opponent_color, sq_to as i8, false, pos as i8, pc as i8){
                        mate_move = pack(pos as u32, sq_to as u32, pc as u32, bt.board[sq_to as usize].abs() as u32, 1);
                        flag = true;
                    }
                    else {
                        flag = false;
                        mate_move = 0;
                        break;
                    }
                }
                if flag && mate_move != 0 {
                    mate_move = pack(pos as u32, sq_to as u32, pc as u32, bt.board[sq_to as usize].abs() as u32, 1);
                    return mate_move;
                }
            }
            // silver promote move
            if pc == SILVER {
                if pcs.contains(&pc_promote) && ((BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_to as usize]) > 0 || (BBREVCOLORPOSITION[local_color] & am.abb_mask[pos as usize]) > 0) {
                    if cnt_e == 0 {
                        if !is_can_capture(bt, am, local_color, local_opponent_color, sq_to as i8, false, pos as i8, pc as i8) && (am.abb_piece_attacks[local_color][GOLD as usize][sq_to as usize] & am.abb_mask[usq_opponent_king]) > 0 {
                            mate_move = pack(pos as u32, sq_to as u32, pc as u32, bt.board[sq_to as usize].abs() as u32, 1);
                            return mate_move;
                        }
                        flag = false;
                        for j in 0..cnt_e
                        {
                            let sq_object = sq_can_escape[j as usize];
                            if sq_to as i8 == sq_object {
                                continue;
                            }
                            if !is_can_escape(bt, am, local_color, sq_to as i8, pc, usq_opponent_king, sq_object as usize, true) && !is_can_capture(bt, am, local_color, local_opponent_color, sq_to as i8, false, pos as i8, pc as i8){
                                mate_move = pack(pos as u32, sq_to as u32, pc as u32, bt.board[sq_to as usize].abs() as u32, 0);
                                flag = true;
                            }
                            else {
                                flag = false;
                                mate_move = 0;
                                break;
                            }
                        }
                        if flag && mate_move != 0 {
                            return mate_move;
                        }
                    }
                }
            }
            if pc < BISHOP
            {
                index += 1;
                continue;
            }
            // rook promote move or bishop promote move
            if pcs.contains(&pc_promote) && SETLONGPIECES.contains(&pc) && ((BBREVCOLORPOSITION[local_color] & am.abb_mask[sq_to as usize]) > 0 || (BBREVCOLORPOSITION[local_color] & am.abb_mask[pos as usize]) > 0) {
                if cnt_e == 0 {
                    if !is_can_capture(bt, am, local_color, local_opponent_color, sq_to as i8, false, pos as i8, pc as i8) && (am.abb_piece_attacks[local_color][KING as usize][sq_to as usize] & am.abb_mask[usq_opponent_king]) > 0 {
                        if am.abb_mask[pos as usize] & BBCOLORPOSITION[local_opponent_color] > 0 || am.abb_mask[sq_to as usize] & BBCOLORPOSITION[local_opponent_color] > 0 {
                            flag_promo = 1;
                        }
                        else {
                            flag_promo = 0; // This case may not be promoted?
                        }
                        mate_move = pack(pos as u32, sq_to as u32, pc as u32, bt.board[sq_to as usize].abs() as u32, flag_promo);
                        return mate_move;
                    }
                }
                flag = false;
                for j in 0..cnt_e
                {
                    let sq_object = sq_can_escape[j as usize];
                    if sq_to as i8 == sq_object {
                        continue;
                    }
                    if !is_can_escape(bt, am, local_color, sq_to as i8, pc, usq_opponent_king, sq_object as usize, true) && !is_can_capture(bt, am, local_color, local_opponent_color, sq_to as i8, false, pos as i8, pc as i8){
                        if am.abb_mask[pos as usize] & BBCOLORPOSITION[local_opponent_color] > 0 || am.abb_mask[sq_to as usize] & BBCOLORPOSITION[local_opponent_color] > 0 {
                            flag_promo = 1;
                        }
                        else {
                            flag_promo = 0;
                        }
                        mate_move = pack(pos as u32, sq_to as u32, pc as u32, bt.board[sq_to as usize].abs() as u32, flag_promo);
                        flag = true;
                    }
                    else {
                        flag = false;
                        mate_move = 0;
                        break;
                    }
                }
                if flag && mate_move != 0 {
                    return mate_move;
                }
            }
            index += 1;
        }
    }
    // You cannot mate opponnent king from neighbour 8 square.
    // You maybe mate opponnent move using knight.
    pc = KNIGHT;
    let bb_occupied = bt.bb_occupied[0] | bt.bb_occupied[1];
    let mut bb = am.abb_piece_attacks[local_opponent_color][pc as usize][usq_opponent_king] & ((!bb_occupied & BBFULL) | bt.bb_occupied[local_opponent_color]);
    while bb > 0 {
        sq_to = (BOARDMAXINDEX - bb.trailing_zeros()).try_into().unwrap();
        bb ^= am.abb_mask[sq_to];
        let bb_opponent_attacks_to_sq = attacks_to_piece(bt, sq_to as i8, opponent_icolor, am);
        if (hand & HANDMASK[pc as usize]) > 0 && bt.board[sq_to as usize] == EMPTY && cnt_e == 0 && bb_opponent_attacks_to_sq == 0 {
            // drop knight
            mate_move = pack(((SQUARENB as i8) + pc - 1) as u32, sq_to as u32, pc as u32, 0, 0);
            return mate_move;
        }
        let mut bb_my_knight_attacks = am.abb_piece_attacks[local_opponent_color][pc as usize][sq_to] & bt.bb_piece[local_color][KNIGHT as usize];
        if bb_my_knight_attacks > 0 && cnt_e == 0 && bb_opponent_attacks_to_sq == 0 {
            pos = (BOARDMAXINDEX - bb_my_knight_attacks.trailing_zeros()).try_into().unwrap();
            bb_my_knight_attacks ^= am.abb_mask[pos as usize];
            bt.bb_piece[local_color][pc as usize] ^= am.abb_mask[pos as usize];
            bt.bb_occupied[local_color] ^= am.abb_mask[pos as usize];
            if is_discover_king2(bt, pos as i8, sq_to as i8, icolor, am) == true {
                continue;
            }
            bt.bb_piece[local_color][pc as usize] ^= am.abb_mask[pos as usize];
            bt.bb_occupied[local_color] ^= am.abb_mask[pos as usize];
            mate_move = pack(pos as u32, sq_to as u32, pc as u32, bt.board[sq_to].abs() as u32, 0);
        }
    }
    if mate_move != 0 {
        return mate_move;
    }
    return null_move;
}

pub fn is_can_escape(bt: &Board, am: &attacks::Attacks, local_color: usize, sq_checker:i8, pc_checker:i8, usq_opponent_king:usize, usq_object:usize, is_promo:bool) ->bool{
    let mut bb_occupied = bt.bb_occupied[0] | bt.bb_occupied[1];
    bb_occupied ^= am.abb_mask[usq_opponent_king] | am.abb_mask[usq_object];
    let mut bb_attacks:u128 = match pc_checker {
        ROOK => am.abb_cross_attacks[sq_checker as usize][&(am.abb_cross_mask[sq_checker as usize] & bb_occupied)],
        DRAGON => am.abb_cross_attacks[sq_checker as usize][&(am.abb_cross_mask[sq_checker as usize] & bb_occupied)] | am.abb_piece_attacks[local_color][KING as usize][sq_checker as usize],
        BISHOP => am.abb_diagonal_attacks[sq_checker as usize][&(am.abb_diagonal_mask[sq_checker as usize] & bb_occupied)],
        HORSE => am.abb_diagonal_attacks[sq_checker as usize][&(am.abb_diagonal_mask[sq_checker as usize] & bb_occupied)] | am.abb_piece_attacks[local_color][KING as usize][sq_checker as usize],
        PAWN|KNIGHT|SILVER => {
            let mut bb:u128 = 0;
            if is_promo == true {bb = am.abb_piece_attacks[local_color][GOLD as usize][sq_checker as usize];}
            else {bb = am.abb_piece_attacks[local_color][pc_checker as usize][sq_checker as usize];}
            bb
        },
        LANCE => {
            let mut bb:u128 = 0;
            if is_promo == true {bb = am.abb_piece_attacks[local_color][GOLD as usize][sq_checker as usize];}
            else {bb = am.abb_lance_attacks[local_color][sq_checker as usize][&(am.abb_lance_mask[local_color][sq_checker as usize] & bb_occupied)];}
            bb
        },
        _ => am.abb_piece_attacks[local_color][pc_checker as usize][sq_checker as usize], 
    };
    bb_attacks &= am.abb_mask[usq_object];
    if bb_attacks > 0 {
        return false;
    }
    return true;
}

pub fn is_can_capture(bt: &mut Board, am: &attacks::Attacks, local_color: usize, local_opponent_color: usize, sq_object:i8, is_drop:bool, ifrom:i8, ipiece:i8) ->bool{
    let bb_myside_attacks = attacks_to_piece(bt, sq_object, local_color as i8, am);
    let myside_attacks_count = bb_myside_attacks.count_ones();
    let bb_opp_attacks = attacks_to_piece(bt, sq_object, local_opponent_color as i8, am);
    let opp_attacks_count = bb_opp_attacks.count_ones();
    if opp_attacks_count > 1 {
        // Above two opponent attacks to the objective square.
        return true;
    }
    if opp_attacks_count == 1 && myside_attacks_count == 0 {
        // Only opponent king's attack to the objective square.
        return true;
    }
    // opponent attacks is equal to or more than myside attacks.
    if opp_attacks_count >= myside_attacks_count {
        if opp_attacks_count == myside_attacks_count && is_drop {
            // Opponent attack is their king's only and only one my side attack is to the objective square.
            // The move is drop move.
            return false;
        }
        if is_drop {
            return true;
        }
        bt.bb_occupied[local_color] ^= am.abb_mask[ifrom as usize];
        bt.bb_piece[local_color][ipiece as usize] ^= am.abb_mask[ifrom as usize];
        let bb = is_attacked(bt, bt.sq_king[local_opponent_color] as i8, local_color as i8, am);
        let bb2 = is_attacked(bt, bt.sq_king[local_color] as i8, local_color as i8, am);
        let bb3:u128 = match ipiece {
            ROOK => {
                let idirec = ADIREC[ifrom as usize][sq_object as usize];
                let mut bb_temp:u128 = 0;
                if idirec.abs() == DIREC_FILE_U2D {
                    bb_temp = is_attacked(bt, sq_object as i8, local_color as i8, am);
                }
                bb_temp
            },
            DRAGON => {
                let idirec = ADIREC[ifrom as usize][sq_object as usize];
                let mut bb_temp:u128 = 0;
                if idirec.abs() == DIREC_FILE_U2D {
                    bb_temp = is_attacked(bt, sq_object as i8, local_color as i8, am);
                }
                bb_temp
            },
            LANCE => {
                let idirec = ADIREC[ifrom as usize][sq_object as usize];
                let mut bb_temp:u128 = 0;
                if idirec.abs() == DIREC_FILE_U2D {
                    bb_temp = is_attacked(bt, sq_object as i8, local_color as i8, am);
                }
                bb_temp
            },
            PAWN => {
                let idirec = ADIREC[ifrom as usize][sq_object as usize];
                let mut bb_temp:u128 = 0;
                if idirec.abs() == DIREC_FILE_U2D {
                    bb_temp = is_attacked(bt, sq_object as i8, local_color as i8, am);
                }
                bb_temp
            },
            _ => 0,
        };
        if bb2 > 0 {
            return true;
        }
        if bb > 0 || bb3 > 0 {
            return false;
        }
        return true;
    }
    return false;
}
