use crate::common::COLORNB;
use crate::common::PIECENB;
use crate::common::SQUARENB;
use crate::common::PLYMAX;
use crate::common::MOVESMAX;
use crate::common::HANDHASH;
use crate::common::HANDMASK;
use crate::common::HANDREVBIT;
use crate::common::SIGNTABLE;
use crate::common::PROMOTE;
use crate::common::BBBLACKPOSITION;
use crate::common::BBWHITEPOSITION;
use crate::common::BBREVCOLORPOSITION;
use crate::common::BBDMZ;
use crate::r#move::cap_piece;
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
use crate::piece::NULL;
use crate::piece::HORSE;
use crate::piece::DRAGON;
use crate::color::BLACK;
use crate::color::WHITE;
use crate::attacks;
use crate::hash;
use crate::r#move;
use crate::tt;
pub struct Board {
    pub bb_occupied: [u128; COLORNB],// 2は後でCOLOR_NBに置き換える
    pub bb_piece: [[u128; PIECENB]; COLORNB],// 2は後でCOLOR_NBに置き換える, 16は後でPIECE_NBに置き換える。
    pub hand: [u32; COLORNB], // 2は後でCOLOR_NBに置き換える
    pub sq_king: [u8; COLORNB], // 2は後でCOLOR_NBに置き換える。
    pub board: [i8; SQUARENB],  // 81は後でSQUARE_NBに置き換える。
    pub root_color: u8,
    pub color: u8,
    pub root_moves: Vec<u32>,// 固定長になってしまうが、一応max = 700手としておく。多分後で定数に変える。
    pub prev_hash: u128, 
    pub current_hash: u128,
    pub hash_array: [u128; PLYMAX], // 後でPLY_MAXを設定する。
    pub ply: u16,
}

impl Board<> {
    pub fn init(&mut self, am: &attacks::Attacks, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB]) {
        self.bb_occupied = [((133955584)|(257)|(130)|(68)|(40)|(65536)|(1024)|(16)),((511<<54)|((1<<80)|1<<72))|((1<<79)|(1<<73))|((1<<78)|(1<<74))|((1<<77)|(1<<75))|(1<<64)|(1<<70)|(1<<76)];
        self.bb_piece = [[0, 133955584, 257, 130, 68, 40, 65536, 1024, 16, 0, 0, 0, 0, 0, 0, 0], [0, (511<<54), ((1<<80)|(1<<72)), ((1<<79)|(1<<73)), ((1<<78)|(1<<74)), ((1<<77)|(1<<75)), (1<<64), (1<<70), (1<<76), 0, 0, 0, 0, 0, 0, 0]];
        self.hand =  [0, 0];
        self.sq_king = [76, 4];
        self.board = [-LANCE, -KNIGHT, -SILVER, -GOLD, -KING, -GOLD, -SILVER, -KNIGHT, -LANCE,
                      EMPTY, -ROOK, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, -BISHOP, EMPTY,
                      -PAWN, -PAWN, -PAWN, -PAWN, -PAWN, -PAWN, -PAWN, -PAWN, -PAWN, 
                      EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, 
                      EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, 
                      EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, 
                      PAWN, PAWN, PAWN, PAWN, PAWN, PAWN, PAWN, PAWN, PAWN, 
                      EMPTY, ROOK, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, BISHOP, -EMPTY,
                      LANCE, KNIGHT, SILVER, GOLD, KING, GOLD, SILVER, KNIGHT, LANCE];
        self.root_color = BLACK;
        self.color = BLACK;
        self.root_moves = vec![];// ここでRootの手を生成して入れてもよい。
        self.prev_hash = 0;
        // ToDo: HashFuncを書く
        self.current_hash = hash::hash_func(self, &am, &ph);
        //println!("{}", self.current_hash);
        //println!("London\n");
        self.ply = 1;// 1にするべきか？
    }

    pub fn do_move(&mut self, m: u32, am: &attacks::Attacks, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB]) {
        self.prev_hash = self.current_hash;
        let local_color = self.color as usize;
        let from = r#move::from(m) as usize;
        let to = r#move::to(m) as usize;
        let piece = r#move::piece_type(m) as usize;
        let ipiece = piece as i8;
        let flag_promo = r#move::flag_promo(m);
        if from >= SQUARENB.try_into().unwrap()
        {
             self.bb_piece[local_color][piece] ^= am.abb_mask[to];
             self.current_hash ^= ph[local_color][piece][to];
             self.hand[local_color] -= HANDHASH[piece];
             let ipiece = piece as i8;
             self.board[to] = -SIGNTABLE[local_color] * ipiece;
             self.bb_occupied[local_color] ^= am.abb_mask[to];
        }
        else
        {
            let bb_set_clear = am.abb_mask[from] | am.abb_mask[to];
            self.bb_occupied[local_color] ^= bb_set_clear;
            self.board[from] = EMPTY;
            if flag_promo > 0
            {
                self.bb_piece[local_color][piece] ^= am.abb_mask[from];
                self.bb_piece[local_color][piece + PROMOTE]  ^= am.abb_mask[to];
                self.current_hash ^= ph[local_color][piece][from] ^ ph[local_color][piece + PROMOTE][to];
                self.board[to] = -SIGNTABLE[local_color] * (ipiece + PROMOTE as i8);
            }
            else
            {
                if ipiece == KING
                {
                    let ito = to as u8;
                    self.sq_king[local_color] = ito;
                }
                self.bb_piece[local_color][piece] ^= bb_set_clear;
                self.current_hash ^= ph[local_color][piece][from] ^ ph[local_color][piece][to];
                self.board[to] = -SIGNTABLE[local_color] * ipiece;
            }
            let icap_piece = r#move::cap_piece(m) as i8;
            //println!("icap_piece = {}", icap_piece);
            if icap_piece > EMPTY
            {
                let mut index = r#move::cap_piece(m) as i32;
                if index as i8 > KING
                {
                    index -= PROMOTE as i32;
                }
                self.hand[local_color] += HANDHASH[index as usize];
                self.bb_piece[local_color ^ 1][icap_piece as usize] ^= am.abb_mask[to];
                self.current_hash ^= ph[local_color ^ 1][icap_piece as usize][to];
                //println!("bb_occupied in do_move0={}", self.bb_occupied[local_color ^ 1]);
                self.bb_occupied[local_color ^ 1] ^= am.abb_mask[to];
                //println!("bb_occupied in do_move=1{}", self.bb_occupied[local_color ^ 1]);
            }
        }
        let local_ply = self.ply as usize;
        self.hash_array[local_ply] = self.prev_hash;
        self.hash_array[local_ply + 1] = self.current_hash;
        self.ply += 1;
        self.color ^= 1;
    }

    pub fn undo_move(&mut self, m: u32, am: &attacks::Attacks) {
        self.current_hash = self.prev_hash;
        let local_color = (self.color ^ 1) as usize;
        let from = r#move::from(m) as usize;
        let to = r#move::to(m) as usize;
        let piece = r#move::piece_type(m) as usize;
        let ipiece = piece as i8;
        let flag_promo = r#move::flag_promo(m);
        if from >= SQUARENB.try_into().unwrap()
        {
             self.bb_piece[local_color][piece] ^= am.abb_mask[to];
             self.hand[local_color] += HANDHASH[piece];
             self.board[to] = EMPTY;
             self.bb_occupied[local_color] ^= am.abb_mask[to];
        }
        else
        {
            let bb_set_clear = am.abb_mask[from] | am.abb_mask[to];
            self.bb_occupied[local_color] ^= bb_set_clear;
            self.board[from] = -SIGNTABLE[local_color] * ipiece;
            if flag_promo > 0
            {
                self.bb_piece[local_color][piece] ^= am.abb_mask[from];
                self.bb_piece[local_color][piece + PROMOTE] ^= am.abb_mask[to];
            }
            else
            {
                if ipiece == KING
                {
                    let ifrom = from as u8;
                    self.sq_king[local_color] = ifrom;
                }
                self.bb_piece[local_color][piece] ^= bb_set_clear;
            }
            let icap_piece= r#move::cap_piece(m) as i32;
            if icap_piece > 0
            {
                let mut index = r#move::cap_piece(m) as i32;
                if icap_piece > KING as i32
                {
                    index -= PROMOTE as i32;
                }
                self.hand[local_color] -= HANDHASH[index as usize];
                self.bb_piece[local_color ^ 1][icap_piece as usize] ^= am.abb_mask[to];
                self.bb_occupied[local_color ^ 1] ^= am.abb_mask[to];
                self.board[to] = SIGNTABLE[local_color] * icap_piece as i8;
            }
            else
            {
                self.board[to] = EMPTY;
            }
        }
        let local_ply = self.ply as usize;
        self.prev_hash = self.hash_array[local_ply - 2];
        self.hash_array[local_ply] = 0;
        self.ply -= 1;
        self.color ^= 1;
    }

    pub fn do_null_move(&mut self) {
        let local_ply = self.ply as usize;
        self.hash_array[local_ply + 1] = self.current_hash;
        self.ply += 1;
    }

    pub fn undo_null_move(&mut self) {
        let local_ply = self.ply as usize;
        self.hash_array[local_ply] = 0;
        self.ply -= 1;
    }

    pub fn is_declaration_win(&mut self) ->i8{
        let mut black_score = 0;
        let mut white_score = 0;
        let mut b_tekijin_piece_count = 0;
        let mut w_tekijin_piece_count = 0;
        let mut b_hand_piece_count: [i8; 8] = [0,0,0,0,0,0,0,0];
        let mut w_hand_piece_count: [i8; 8] = [0,0,0,0,0,0,0,0];
        let mut b_board_piece_count: [i8; PIECENB] = [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0];
        let mut w_board_piece_count: [i8; PIECENB] = [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0];
        let b = BLACK as usize;
        let w = WHITE as usize;
        let k = KING as usize;
        let bb0 = self.bb_piece[b][k] & BBWHITEPOSITION;
        let bb1 = self.bb_piece[w][k] & BBBLACKPOSITION;
        if bb0 == 0 && bb1 == 0
        {
            return 0;
        }
        if bb0 > 0
        {
            for pc in PAWN..ROOK + 1
            {
                let upc = pc as usize;
                let h = ((self.hand[b] & HANDMASK[upc]) >> HANDREVBIT[upc]) as i8;
                b_hand_piece_count[upc] = h;
                if pc >= BISHOP
                {
                    black_score += 5 * b_hand_piece_count[upc];
                }
                else
                {
                    black_score += b_hand_piece_count[upc];
                }
            }
            for pc in PAWN..DRAGON + 1
            {
                if pc == KING || pc == NULL
                {
                    continue;
                }
                let upc = pc as usize;
                let mut bb_object = self.bb_piece[b][upc] & BBREVCOLORPOSITION[b];
                b_board_piece_count[upc] = bb_object.count_ones() as i8;
                b_tekijin_piece_count += b_board_piece_count[upc];
                let bb_temp = BBDMZ | BBREVCOLORPOSITION[w];
                bb_object = bb_temp & self.bb_piece[b][upc];
                b_board_piece_count[upc] += bb_object.count_ones() as i8;
                if pc == BISHOP || pc == ROOK || pc >= HORSE
                {
                    black_score += 5 * b_board_piece_count[upc];
                }
                else
                {
                    black_score += b_board_piece_count[upc];
                }
            }
        }
        if bb1 > 0
        {
            for pc in PAWN..ROOK + 1
            {
                let upc = pc as usize;
                let h = ((self.hand[w] & HANDMASK[upc]) >> HANDREVBIT[upc]) as i8;
                w_hand_piece_count[upc] = h;
                if pc >= BISHOP
                {
                    white_score += 5 * w_hand_piece_count[upc];
                }
                else
                {
                    white_score += w_hand_piece_count[upc];
                }
            }
            for pc in PAWN..DRAGON + 1
            {
                if pc == NULL
                {
                    continue;
                }
                let upc = pc as usize;
                let mut bb_object = self.bb_piece[w][upc] & BBREVCOLORPOSITION[w];
                w_board_piece_count[upc] = bb_object.count_ones() as i8;
                w_tekijin_piece_count += w_board_piece_count[upc];
                let bb_temp = BBDMZ | BBREVCOLORPOSITION[b];
                bb_object = bb_temp & self.bb_piece[w][upc];
                b_board_piece_count[upc] += bb_object.count_ones() as i8;
                if pc == KING
                {
                    continue;
                }
                if pc == BISHOP || pc == ROOK || pc >= HORSE
                {
                    white_score += 5 * w_board_piece_count[upc];
                }
                else
                {
                    white_score += w_board_piece_count[upc];
                }
            }
        }
        if bb0 > 0 && black_score >= 28 && b_tekijin_piece_count >= 10
        {
            return 1;
        }
        if bb1 > 0 && white_score >= 27 && w_tekijin_piece_count >= 10
        {
            return 2;
        }
        return 0;
    }

    // ※TTの読み取りにロックは必要か？
    pub fn is_repetition(&mut self, _tt: &tt::TT) ->i8{
        let limit = self.ply - 12;
        if limit < 1
        {
            return 0;
        }
        let mut counter = 0;
        let mut i = self.ply;
        while i >= counter
        {
            let ui = i as usize;
            if self.current_hash == self.hash_array[ui]
            {
                counter += 1;
            }
            i -= 1;
        }
        // 手抜きのため、同一局面3回で千日手と判定する。
        if counter > 2
        {
            if _tt.is_check.read().unwrap().contains_key(&self.current_hash)
            {
                let b = _tt.is_check.read().unwrap()[&self.current_hash];
                if b == false
                {
                    return 1;// 千日手
                }
                else
                {
                    return 2;// 連続王手の千日手
                }
            }
        }
        return 0;
    }
}