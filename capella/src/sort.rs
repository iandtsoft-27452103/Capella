use crate::common::MOVESMAX;
use crate::common::PLYMAX;

pub struct MoveAndScore{
    pub m: u32,
    pub score: i32
}

impl MoveAndScore<>{
    pub fn init(&mut self){
        self.m = 0;
        self.score = 0;
    }
    pub fn merge(a:&mut [[MoveAndScore; PLYMAX]; MOVESMAX], b:&mut [[MoveAndScore; PLYMAX]; MOVESMAX], left:i16, mid:i16, right:i16, ply:i16){
        let mut i = left;
        let mut j = mid;
        let mut ui = left as usize;
        let mut uj = mid as usize;
        let mut uk:usize = 0;
        let mut l:i16 = 0;
        let local_ply = ply as usize;
        while i < mid && j < right
        {
            if a[local_ply][ui].score <= a[local_ply][uj].score
            {
                b[local_ply][uk].m = a[local_ply][ui].m;
                b[local_ply][uk].score = a[local_ply][ui].score;
                uk += 1;
                ui += 1;
            }
            else
            {
                b[local_ply][uk].m = a[local_ply][uj].m;
                b[local_ply][uk].score = a[local_ply][uj].score;
                uk += 1;
                uj += 1;
            }
        }
        if i == mid 
        {
            while j < right
            {
                b[local_ply][uk].m = a[local_ply][uj].m;
                b[local_ply][uk].score = a[local_ply][uj].score;
                uk += 1;
                uj += 1;
            }
        }
        else
        {
            while i < mid
            {
                b[local_ply][uk].m = a[local_ply][uj].m;
                b[local_ply][uk].score = a[local_ply][uj].score;
                uk += 1;
                uj += 1;
            }
        }
        let k = uk as i16;
        let uleft = left as usize;
        for l in 0..k-1
        {
            let ul = l as usize;
            a[local_ply][uleft + ul].m = b[local_ply][ul].m;
            a[local_ply][uleft + ul].score = b[local_ply][ul].score;
        }
    }
    pub fn merge_sort(a:&mut [[MoveAndScore; PLYMAX]; MOVESMAX], b:&mut [[MoveAndScore; PLYMAX]; MOVESMAX], left:i16, right:i16, ply:i16){
        if left == right || left == right - 1
        {
            return;
        }
        let mid:i16 = (left + right) / 2;
        Self::merge_sort(a, b, left, mid, ply);
        Self::merge_sort(a, b, mid, right, ply);
        Self::merge(a, b, left, mid, right, ply);
    }
}