use crate::common::SQUARENB;
use crate::direction::ADIREC;
//use crate::direction::DIREC_MISC;
use crate::direction::DIREC_DIAG1_D2U;
use crate::direction::DIREC_DIAG1_U2D;
use crate::direction::DIREC_DIAG2_D2U;
use crate::direction::DIREC_DIAG2_U2D;
use crate::direction::DIREC_FILE_D2U;
use crate::direction::DIREC_FILE_U2D;
use crate::direction::DIREC_RANK_L2R;
use crate::direction::DIREC_RANK_R2L;
use crate::direction::DIREC_KNIGHT_L_D2U;
use crate::direction::DIREC_KNIGHT_L_U2D;
use crate::direction::DIREC_KNIGHT_R_D2U;
use crate::direction::DIREC_KNIGHT_R_U2D;
use crate::r#move::from;
use crate::r#move::to;
use crate::r#move::piece_type;
use crate::r#move::flag_promo;
use crate::piece::PAWN;
use crate::piece::LANCE;
use crate::piece::KNIGHT;
use crate::piece::SILVER;
use crate::piece::GOLD;
use crate::piece::BISHOP;
use crate::piece::ROOK;

pub const EMPTY: u8 = 0;
pub const UP_LEFT: u8 = 1;
pub const UP: u8 = 2;
pub const UP_RIGHT: u8 = 3;
pub const LEFT: u8 = 4; 
pub const RIGHT: u8 = 5;
pub const DOWN_LEFT: u8 = 6;
pub const DOWN : u8 = 7;
pub const DOWN_RIGHT : u8 = 8;
pub const UP_LEFT_KNIGHT: u8 = 9;
pub const UP_RIGHT_KNIGHT: u8 = 10;
pub const DOWN_LEFT_KNIGHT: u8 = 11;
pub const DOWN_RIGHT_KNIGHT: u8 = 12;
pub const UP_LEFT_PRO :u8 = 13;
pub const UP_PRO : u8 = 14;
pub const UP_RIGHT_PRO: u8 = 15;
pub const LEFT_PRO :u8 = 16;
pub const RIGHT_PRO: u8 = 17;
pub const DOWN_LEFT_PRO: u8 = 18;
pub const DOWN_PRO : u8 = 19;
pub const DOWN_RIGHT_PRO : u8 = 20;
pub const UP_LEFT_KNIGHT_PRO: u8 = 21;
pub const UP_RIGHT_KNIGHT_PRO: u8 = 22;
pub const DOWN_LEFT_KNIGHT_PRO: u8 = 23;
pub const DOWN_RIGHT_KNIGHT_PRO:u8 = 24;
pub const DROP_PAWN : u8 = 25;
pub const DROP_LANCE : u8 = 26;
pub const DROP_KNIGHT : u8 = 27;
pub const DROP_SILVER : u8 = 28;
pub const DROP_GOLD : u8 = 29;
pub const DROP_BISHOP : u8 = 30;
pub const DROP_ROOK : u8 = 31;

pub fn make_output_label(m: u32) -> u16{
    let ifrom = from(m);
    let pc = piece_type(m) as i8;
    let mut label = 0;
    let mut class_number:u8 = 0;
    if ifrom >= SQUARENB as u32 {
        class_number = match pc {
        PAWN => DROP_PAWN,
        LANCE => DROP_LANCE,
        KNIGHT => DROP_KNIGHT,
        SILVER => DROP_SILVER,
        GOLD => DROP_GOLD,
        BISHOP => DROP_BISHOP,
        ROOK => DROP_ROOK,
        _ => EMPTY
        };
    } 
    else
    {
        let ito = to(m);
        let d = ADIREC[ifrom as usize][ito as usize];
        let is_promo = flag_promo(m);
        if is_promo == 0 {
            class_number = match d {
            DIREC_DIAG1_U2D => DOWN_LEFT,
            DIREC_DIAG1_D2U => UP_RIGHT,
            DIREC_DIAG2_U2D => DOWN_RIGHT,
            DIREC_DIAG2_D2U => UP_LEFT,
            DIREC_FILE_U2D => DOWN,
            DIREC_FILE_D2U => UP,
            DIREC_RANK_L2R => RIGHT,
            DIREC_RANK_R2L => LEFT,
            DIREC_KNIGHT_L_U2D => DOWN_RIGHT_KNIGHT,
            DIREC_KNIGHT_R_U2D => DOWN_LEFT_KNIGHT,
            DIREC_KNIGHT_L_D2U => UP_RIGHT_KNIGHT,
            DIREC_KNIGHT_R_D2U => UP_LEFT_KNIGHT,            
            _ => EMPTY
            };
        }
        else 
        {
            class_number = match d {
            DIREC_DIAG1_U2D => DOWN_LEFT_PRO,
            DIREC_DIAG1_D2U => UP_RIGHT_PRO,
            DIREC_DIAG2_U2D => DOWN_RIGHT_PRO,
            DIREC_DIAG2_D2U => UP_LEFT_PRO,
            DIREC_FILE_U2D => DOWN_PRO,
            DIREC_FILE_D2U => UP_PRO,
            DIREC_RANK_L2R => RIGHT_PRO,
            DIREC_RANK_R2L => LEFT_PRO,
            DIREC_KNIGHT_L_U2D => DOWN_RIGHT_KNIGHT_PRO,
            DIREC_KNIGHT_R_U2D => DOWN_LEFT_KNIGHT_PRO,
            DIREC_KNIGHT_L_D2U => UP_RIGHT_KNIGHT_PRO,
            DIREC_KNIGHT_R_D2U => UP_LEFT_KNIGHT_PRO,            
            _ => EMPTY
            };
        }
    }
    let ito = to(m) as u16;
    let temp_labe1:u16 = (class_number as u16) * SQUARENB as u16 + ito;
    return (class_number as u16) * SQUARENB as u16 + ito;
}