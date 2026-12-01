pub const COLORNB: usize = 2;
pub const PIECENB: usize = 16;
pub const SQUARENB: usize = 81;
pub const BOARDMAXINDEX: u32 = 80;
pub const CHKTABLENB: usize = 5;// 後で変更することになるかも。
pub const SIGNTABLE: [i8; COLORNB] = [-1, 1];
pub const FILENB: usize = 9;
pub const IFILENB: i8 = 9;
pub const RANKNB: usize = 9;
pub const PROMOTE: usize = 8;
pub const MOVESMAX: usize = 700;
pub const PIECECANDROP: usize = 8;// ROOK+1
pub const PLYMAX: usize = 1024;
pub const VALUEMAX: i16 = 32767;
pub const VALUEMIN: i16 = -VALUEMAX;
pub const VALUEDRAW: i16 = 0;
// pub const BITDIFF: u8 = 47; // 128 - SQUARENB
pub const HANDPAWN: u32 = 1;
pub const HANDLANCE: u32 = 1 << 5;
pub const HANDKNIGHT: u32 = 1 << 8;
pub const HANDSILVER: u32 = 1 << 11;
pub const HANDGOLD: u32 = 1 << 14;
pub const HANDBISHOP: u32 = 1 << 17;
pub const HANDROOK: u32 = 1 << 19;
pub const HANDHASH: [u32; 8] = [0, HANDPAWN, HANDLANCE, HANDKNIGHT, HANDSILVER, HANDGOLD, HANDBISHOP, HANDROOK];
pub const HANDREVBIT: [i8; 8]  = [-1, 0, 5, 8, 11, 14, 17, 19];
pub const HANDMASK: [u32; 8] = [0, 31, 224, 1792, 14336, 114688, 393216, 1572864];
pub const PIECELIMIT: [u32; 8] = [0, 18, 4, 4, 4, 4, 2, 2];
pub const SQUAREEDGE: [bool; SQUARENB] = [true,  true,  true,  true,  true,  true,  true,  true, true,
                                          true, false, false, false, false, false, false, false, true,
                                          true, false, false, false, false, false, false, false, true,
                                          true, false, false, false, false, false, false, false, true,
                                          true, false, false, false, false, false, false, false, true,
                                          true, false, false, false, false, false, false, false, true,
                                          true, false, false, false, false, false, false, false, true,
                                          true, false, false, false, false, false, false, false, true,
                                          true,  true,  true,  true,  true,  true,  true,  true, true];
pub const STRCSA: [&str; SQUARENB + 7] = ["91", "81", "71", "61", "51", "41", "31", "21", "11",
                                      "92", "82", "72", "62", "52", "42", "32", "22", "12",
                                      "93", "83", "73", "63", "53", "43", "33", "23", "13",
                                      "94", "84", "74", "64", "54", "44", "34", "24", "14",
                                      "95", "85", "75", "65", "55", "45", "35", "25", "15",
                                      "96", "86", "76", "66", "56", "46", "36", "26", "16",
                                      "97", "87", "77", "67", "57", "47", "37", "27", "17",
                                      "98", "88", "78", "68", "58", "48", "38", "28", "18",
                                      "99", "89", "79", "69", "59", "49", "39", "29", "19",
                                      "00", "00", "00", "00", "00", "00", "00"];
pub const STRUSI: [&str; SQUARENB] = ["9a", "8a", "7a", "6a", "5a", "4a", "3a", "2a", "1a",
                                      "9b", "8b", "7b", "6b", "5b", "4b", "3b", "2b", "1b",
                                      "9c", "8c", "7c", "6c", "5c", "4c", "3c", "2c", "1c",
                                      "9d", "8d", "7d", "6d", "5d", "4d", "3d", "2d", "1d",
                                      "9e", "8e", "7e", "6e", "5e", "4e", "3e", "2e", "1e",
                                      "9f", "8f", "7f", "6f", "5f", "4f", "3f", "2f", "1f",
                                      "9g", "8g", "7g", "6g", "5g", "4g", "3g", "2g", "1g",
                                      "9h", "8h", "7h", "6h", "5h", "4h", "3h", "2h", "1h",
                                      "9i", "8i", "7i", "6i", "5i", "4i", "3i", "2i", "1i"];
pub const STRPIECE: [&str; PIECENB] = ["", "FU", "KY", "KE", "GI", "KI", "KA", "HI", "OU", "TO", "NY", "NK", "NG", "", "UM", "RY"];
//CSATOSQ, USITOSQはmap.rsに定義している。
pub const BBBLACKPOSITION: u128 = 0x7FFFFFF;
pub const BBWHITEPOSITION: u128 = 0x7FFFFFF << 54;
pub const BBCOLORPOSITION: [u128; COLORNB] = [BBBLACKPOSITION, BBWHITEPOSITION];
pub const BBREVCOLORPOSITION: [u128; COLORNB] = [BBWHITEPOSITION, BBBLACKPOSITION];
pub const BBDMZ: u128 = 0x7FFFFFF << 27;
pub const BBFULL: u128 = (1 << 81) - 1;
pub const BBFILE: [u128; FILENB] = [ 0x100804020100804020100, 
                               (0x100804020100804020100 >> 1),
                               (0x100804020100804020100 >> 2),
                               (0x100804020100804020100 >> 3),
                               (0x100804020100804020100 >> 4),
                               (0x100804020100804020100 >> 5),
                               (0x100804020100804020100 >> 6),
                               (0x100804020100804020100 >> 7),
                               (0x100804020100804020100 >> 8)];
pub const BBRANK: [u128; RANKNB] = [((0x200-1) << 72),
                                    ((0x200-1) << 63),
                                    ((0x200-1) << 54),
                                    ((0x200-1) << 45),
                                    ((0x200-1) << 36),
                                    ((0x200-1) << 27),
                                    ((0x200-1) << 18),
                                    ((0x200-1) << 9),
                                    ((0x200-1))];
pub const BBKNIGHTMUSTPROMOTE: [u128; COLORNB] = [(BBRANK[0]|BBRANK[1]), (BBRANK[7] | BBRANK[8])];
pub const BBBLANCEMASK: [u128; RANKNB] = [0, BBRANK[0], (BBRANK[0]|BBRANK[1]), (BBRANK[0]|BBRANK[1]|BBRANK[2]), (BBRANK[0]|BBRANK[1]|BBRANK[2]|BBRANK[3]), (BBRANK[0]|BBRANK[1]|BBRANK[2]|BBRANK[3]|BBRANK[4]), (BBRANK[0]|BBRANK[1]|BBRANK[2]|BBRANK[3]|BBRANK[4]|BBRANK[5]), (BBRANK[0]|BBRANK[1]|BBRANK[2]|BBRANK[3]|BBRANK[4]|BBRANK[5]|BBRANK[6]), (BBRANK[0]|BBRANK[1]|BBRANK[2]|BBRANK[3]|BBRANK[4]|BBRANK[5]|BBRANK[6]|BBRANK[7])];
pub const BBWLANCEMASK: [u128; RANKNB] = [(BBRANK[1]|BBRANK[2]|BBRANK[3]|BBRANK[4]|BBRANK[5]|BBRANK[6]|BBRANK[7]|BBRANK[8]), (BBRANK[2]|BBRANK[3]|BBRANK[4]|BBRANK[5]|BBRANK[6]|BBRANK[7]|BBRANK[8]), (BBRANK[3]|BBRANK[4]|BBRANK[5]|BBRANK[6]|BBRANK[7]|BBRANK[8]), (BBRANK[4]|BBRANK[5]|BBRANK[6]|BBRANK[7]|BBRANK[8]), (BBRANK[5]|BBRANK[6]|BBRANK[7]|BBRANK[8]), (BBRANK[6]|BBRANK[7]|BBRANK[8]), (BBRANK[7]|BBRANK[8]), BBRANK[8], 0];
pub const BBLANCEMASK: [[u128; RANKNB]; COLORNB] = [BBBLANCEMASK, BBWLANCEMASK];
pub const BBPAWNLANCECANDROP: [u128; COLORNB] = [4722366482869645213695, 2417851639229258349411840];
pub const BBKNIGHTCANDROP: [u128; COLORNB] = [9223372036854775807, 2417851639229258349150208];
pub const BBOTHERSCANDROP: u128 = (1 << 81) - 1;
pub const RANDM: usize = 397;
pub const RANDN: usize = 624;
pub const MASKU: u32 = 0x80000000;
pub const MASKL: u32 = 0x7fffffff;
pub const MASK32: u32 = 0xffffffff;
pub const DELTATABLE: [i8; COLORNB] = [-9, 9];
pub const FILE1:i8 = 0;
pub const FILE2:i8 = 1;
pub const FILE3:i8 = 2;
pub const FILE4:i8 = 3;
pub const FILE5:i8 = 4;
pub const FILE6:i8 = 5;
pub const FILE7:i8 = 6;
pub const FILE8:i8 = 7;
pub const FILE9:i8 = 8;
pub const FILETABLE: [i8; SQUARENB] = [FILE1, FILE2, FILE3, FILE4, FILE5, FILE6, FILE7, FILE8, FILE9, 
                                       FILE1, FILE2, FILE3, FILE4, FILE5, FILE6, FILE7, FILE8, FILE9, 
                                       FILE1, FILE2, FILE3, FILE4, FILE5, FILE6, FILE7, FILE8, FILE9, 
                                       FILE1, FILE2, FILE3, FILE4, FILE5, FILE6, FILE7, FILE8, FILE9, 
                                       FILE1, FILE2, FILE3, FILE4, FILE5, FILE6, FILE7, FILE8, FILE9, 
                                       FILE1, FILE2, FILE3, FILE4, FILE5, FILE6, FILE7, FILE8, FILE9, 
                                       FILE1, FILE2, FILE3, FILE4, FILE5, FILE6, FILE7, FILE8, FILE9, 
                                       FILE1, FILE2, FILE3, FILE4, FILE5, FILE6, FILE7, FILE8, FILE9, 
                                       FILE1, FILE2, FILE3, FILE4, FILE5, FILE6, FILE7, FILE8, FILE9 ];
pub const SETEMPTYNUM: [&str; RANKNB + 1] = ["", "1", "2", "3", "4", "5", "6","7", "8", "9"];
pub const SETHANDNUM: [&str; RANKNB + 1] = ["0", "1", "2", "3", "4", "5", "6","7", "8", "9"];