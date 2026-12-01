use crate::common;
use crate::board;
use crate::attacks;

pub struct RandWorkT {
    pub count :i32,
    pub cnst :[u32; 2],
    pub vec :[u32; common::RANDN],
}

impl RandWorkT {
    pub fn new()-> Self {
        Self {
            count: common::RANDN.try_into().unwrap(),
            cnst: [0, 0x9908b0df],
            vec: [0;common::RANDN],
        }
    }
}

pub fn ini_random_table()->[[[u128; common::SQUARENB]; common::PIECENB]; common::COLORNB] {
    let mut piece_hash: [[[u128; common::SQUARENB]; common::PIECENB]; common::COLORNB] = [[[0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81]], [[0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81], [0;81]]];
    let mut rwt: RandWorkT;
    let uv: u64 = 5489;
    let mut i: usize = 0;
    let mut j: usize = 0;
    let mut k: usize = 0;
    rwt = RandWorkT::new();
    rwt = ini_rand(rwt, uv);
    while i < common::COLORNB.try_into().unwrap() {
        j = 0;
        while j < common::PIECENB.try_into().unwrap() {
            k = 0;
            while k < common::SQUARENB.try_into().unwrap() {
                piece_hash[i][j][k] = rand128(&mut rwt);
                //println!("{}", piece_hash[i][j][k]);
                // ここが未実装
                k += 1;
            }
            j += 1;
        }
        i += 1;
    }
    return piece_hash;
}

pub fn ini_rand(mut rwt: RandWorkT, u: u64)-> RandWorkT {
    let mut i: u64= 0;
    let mut s: usize = 0;
    let mut v: u64 = u & 4294967295;
    let mut temp_v: u64 = 0;
    //println!("{}", v);
    while i < common::RANDN.try_into().unwrap() {
        //v = 4294967295 & (i + 1812433253 * (v ^ (v >> 30)));
        v = 4294967295 & (i + 1812433253 * (v ^ (v >> 30)));
        //v &= common::MASK32;
        rwt.vec[s] = v as u32;
        //println!("{}",v);
        //println!("{}", s);
        s += 1;
        i += 1;
    }
    return rwt;
}

pub fn rand32(mut rwt: &mut RandWorkT) ->u32{
    let mut u: u32 = 0;
    let mut us: usize = 0;
    if rwt.count == common::RANDN as i32 {
        rwt.count = 0;
        let mut limit: usize = common::RANDN - common::RANDM;
        let mut i: usize = 0;
        let mut u0: u32 = 0;
        let mut u1: u32 = 0;
        let mut u2: u32 = 0;
        while i < limit {
            u = rwt.vec[i] & common::MASKU;
            u |= rwt.vec[i + 1] & common::MASKL;
            us = u.try_into().unwrap();
            u0 = rwt.vec[i + common::RANDM];
            u1 = u >> 1;
            u2 = rwt.cnst[us & 1];
            rwt.vec[i] = u0 ^ u1 ^ u2;
            i += 1;
        }
        i = limit + 1;
        let mut limit2:usize = common::RANDN - 1;
        while i < limit2 {
            u = rwt.vec[i] & common::MASKU;
            u |= rwt.vec[i + 1] & common::MASKL;
            us = u.try_into().unwrap();
            u0 = rwt.vec[i + common::RANDM - common::RANDN];
            u1 = u >> 1;
            u2 = rwt.cnst[us & 1];
            rwt.vec[i] = u0 ^ u1 ^ u2;
            i += 1;
        }
        u = rwt.vec[common::RANDN - 1] & common::MASKU;
        u |= rwt.vec[0] & common::MASKL;
        us = u.try_into().unwrap();
        u0 = rwt.vec[common::RANDM - 1];
        u1 = u >> 1;
        u2 = rwt.cnst[us & 1];
        rwt.vec[common::RANDN - 1] = u0 ^ u1^ u2;
    }
    us = rwt.count.try_into().unwrap();
    u = rwt.vec[us];
    rwt.count += 1;
    u ^= u >> 11;
    u ^= (u << 7) & 0x9d2c5680;
    u ^= (u << 15) & 0xefc60000;
    u ^= u >> 18;
    return u;
}

pub fn rand64(mut rwt: &mut RandWorkT) ->u64{
    let mut h: u64 = rand32(&mut rwt).into();
    let mut l: u64 = rand32(&mut rwt).into();
    let mut v: u64 = l | (h << 32);
    return v
}

pub fn rand128(mut rwt: &mut RandWorkT) ->u128{
    let mut h: u128 = rand64(&mut rwt).into();
    let mut l: u128 = rand64(&mut rwt).into();
    let mut v: u128 = l | (h << 64);
    return v
}

pub fn hash_func(bt: &board::Board, am: &attacks::Attacks, ph: &[[[u128; common::SQUARENB]; common::PIECENB]; common::COLORNB]) ->u128{
    let mut h: u128 = 0;
    for c in 0..common::COLORNB {
        for pc in 1..common::PIECENB {
            let mut bb: u128 = bt.bb_piece[c][pc];
            while bb > 0 {
                let sq: usize = (common::BOARDMAXINDEX - bb.trailing_zeros()).try_into().unwrap();
                bb ^= am.abb_mask[sq];
                h ^= ph[c][pc][sq];
            }
        }
    }
    return h;
}
