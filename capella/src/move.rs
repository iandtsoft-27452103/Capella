/*
xxxxxxxx xxxxxxxx x1111111 To Square
xxxxxxxx xx111111 1xxxxxxx From Square
xxxxxxxx x1xxxxxx xxxxxxxx Is Promote
xxxxx111 1xxxxxxx xxxxxxxx Moved Piece
x1111xxx xxxxxxxx xxxxxxxx Captured Piece
*/

pub fn from(m: u32) ->u32{
    return (m >> 7) & 0x007f;
}

pub fn to(m: u32) ->u32{
    return m & 0x007f;
}

pub fn flag_promo(m: u32) ->u32{
    return (m >> 14) & 1;
}

pub fn piece_type(m: u32) ->u32{
    return (m >> 15) & 0x000f;
}

pub fn cap_piece(m: u32) ->u32{
    return (m >> 19) & 0x000f;
}

// for null move pruning
pub fn nullmove() ->u32{
    return 1 << 23;
}

pub fn pack(from: u32, to: u32, piece: u32, cap_piece: u32, promo: u32) ->u32{
    let v:u32 = (cap_piece << 19) | (piece << 15) | (promo << 14) | (from << 7) | to;
    return v;
}
