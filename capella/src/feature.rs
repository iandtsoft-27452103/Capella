use crate::attacks::Attacks;
use crate::board::Board;
use crate::common::SQUARENB;
use crate::common::COLORNB;
use crate::common::PIECENB;
use crate::common::BOARDMAXINDEX;
use crate::common::PIECECANDROP;
use crate::common::HANDMASK;
use crate::common::HANDREVBIT;
use crate::common::PIECELIMIT;
use crate::piece::NULL;
use crate::sfen::to_board;
use crate::CommonMap;
use burn::tensor::Float;
use burn::Tensor;
use burn::tensor::Shape;
use burn_backend::Backend;
use burn_cuda::CudaDevice;
use burn_backend::tensor::TensorKind;

const BATCH_SIZE: usize = 32;
const BATCH_SIZE2: usize = 2;
const BATCH_SIZE3: usize = 16;

//pub fn make_input_features<B: Backend>(bt: &Board, am: &Attacks) ->Tensor<B,4> {
pub fn make_input_features(str_sfen: Vec<&str>, am: &Attacks, cm: &CommonMap, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB]) -> [[[f32; SQUARENB]; 105]; BATCH_SIZE] {
    const DIM:usize = 3;
    let ith = str_sfen.len();
    //const BATCHSIZE: usize = 32;// this is not good implementation;
    //let mut x:Tensor<B, DIM, Float> = Tensor::<B, DIM>::zeros(Shape::new([1, 105, SQUARENB]), &B::Device::default());
    let mut x0:[[[f32; SQUARENB]; 105]; BATCH_SIZE] = [[[0.0; SQUARENB]; 105]; BATCH_SIZE];
    for i in 0..ith {
        let bt = to_board(str_sfen[i], am, cm, ph);
        let mut index:usize = 0;
        for c in 0..COLORNB{
            for pc in 1..PIECENB{
                if pc == NULL as usize {
                    continue;
                }
                let mut bb = bt.bb_piece[c][pc];
                while bb > 0 {
                    let sq: usize = (BOARDMAXINDEX - bb.trailing_zeros()).try_into().unwrap();
                    bb ^= am.abb_mask[sq];
                    x0[i][index][sq] = 1.0;
                }
                index += 1;
            }
            for pc in 1..PIECECANDROP{
                let n_hand = (bt.hand[c] & HANDMASK[pc]) >> HANDREVBIT[pc];
                for _ in 0.. n_hand {
                    for sq in 0..SQUARENB - 1 {
                        x0[i][index][sq] = 1.0;
                    }
                    index += 1;
                }
                index += PIECELIMIT[pc] as usize - n_hand as usize;
            }
        }
        if bt.color == 0 {
            for sq in 0..SQUARENB {
                x0[i][104][sq] = 1.0;
            }
        }
    }

    //let mut x:Tensor<B, DIM, Float> = Tensor::<B, DIM>::zeros(Shape::new([32, 105, SQUARENB]), &B::Device::default());
    //let mut x:Tensor<B, DIM, Float> = Tensor::<B, DIM>::from_data(x0, &B::Device::default());
    //return x.reshape([BATCHSIZE, 105, 9, 9]);
    return x0;
}

// for prediction test
pub fn make_input_features2(str_sfen: Vec<&str>, am: &Attacks, cm: &CommonMap, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB]) -> [[[f32; SQUARENB]; 105]; BATCH_SIZE2] {
    //const DIM:usize = 16;
    //const BATCHSIZE: usize = 32;// this is not good implementation;
    //let mut x:Tensor<B, DIM, Float> = Tensor::<B, DIM>::zeros(Shape::new([1, 105, SQUARENB]), &B::Device::default());
    let mut x0:[[[f32; SQUARENB]; 105]; BATCH_SIZE2] = [[[0.0; SQUARENB]; 105]; BATCH_SIZE2];
    let limit = str_sfen.len();
    for i in 0..limit {
        let bt = to_board(str_sfen[i], am, cm, ph);
        let mut index:usize = 0;
        for c in 0..COLORNB {
            for pc in 1..PIECENB {
                if pc == NULL as usize {
                    continue;
                }
                let mut bb = bt.bb_piece[c][pc];
                while bb > 0 {
                    let sq: usize = (BOARDMAXINDEX - bb.trailing_zeros()).try_into().unwrap();
                    bb ^= am.abb_mask[sq];
                    x0[i][index][sq] = 1.0;
                }
                index += 1;
            }
            for pc in 1..PIECECANDROP{
                let n_hand = (bt.hand[c] & HANDMASK[pc]) >> HANDREVBIT[pc];
                for _ in 0.. n_hand {
                    for sq in 0..SQUARENB - 1 {
                        x0[i][index][sq] = 1.0;
                    }
                    index += 1;
                }
                index += PIECELIMIT[pc] as usize - n_hand as usize;
            }
        }
        if bt.color == 0 {
            for sq in 0..SQUARENB {
                x0[i][104][sq] = 1.0;
            }
        }
    }

    //let mut x:Tensor<B, DIM, Float> = Tensor::<B, DIM>::zeros(Shape::new([32, 105, SQUARENB]), &B::Device::default());
    //let mut x:Tensor<B, DIM, Float> = Tensor::<B, DIM>::from_data(x0, &B::Device::default());
    //return x.reshape([BATCHSIZE, 105, 9, 9]);
    return x0;
}

// for prediction test
pub fn make_input_features3(str_sfen: Vec<&str>, am: &Attacks, cm: &CommonMap, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB]) -> [[[f32; SQUARENB]; 105]; 1] {
    //const DIM:usize = 16;
    //const BATCHSIZE: usize = 32;// this is not good implementation;
    //let mut x:Tensor<B, DIM, Float> = Tensor::<B, DIM>::zeros(Shape::new([1, 105, SQUARENB]), &B::Device::default());
    let mut x0:[[[f32; SQUARENB]; 105]; 1] = [[[0.0; SQUARENB]; 105]; 1];
    //let limit = str_sfen.len();
    for i in 0..1 {
        let bt = to_board(str_sfen[i], am, cm, ph);
        let mut index:usize = 0;
        for c in 0..COLORNB {
            for pc in 1..PIECENB {
                if pc == NULL as usize {
                    continue;
                }
                let mut bb = bt.bb_piece[c][pc];
                while bb > 0 {
                    let sq: usize = (BOARDMAXINDEX - bb.trailing_zeros()).try_into().unwrap();
                    bb ^= am.abb_mask[sq];
                    x0[i][index][sq] = 1.0;
                }
                index += 1;
            }
            for pc in 1..PIECECANDROP{
                let n_hand = (bt.hand[c] & HANDMASK[pc]) >> HANDREVBIT[pc];
                for _ in 0.. n_hand {
                    for sq in 0..SQUARENB - 1 {
                        x0[i][index][sq] = 1.0;
                    }
                    index += 1;
                }
                index += PIECELIMIT[pc] as usize - n_hand as usize;
            }
        }
        if bt.color == 0 {
            for sq in 0..SQUARENB {
                x0[i][104][sq] = 1.0;
            }
        }
    }

    //let mut x:Tensor<B, DIM, Float> = Tensor::<B, DIM>::zeros(Shape::new([32, 105, SQUARENB]), &B::Device::default());
    //let mut x:Tensor<B, DIM, Float> = Tensor::<B, DIM>::from_data(x0, &B::Device::default());
    //return x.reshape([BATCHSIZE, 105, 9, 9]);
    return x0;
}

pub fn make_input_features4(str_sfen: Vec<&str>, am: &Attacks, cm: &CommonMap, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB]) -> [[[f32; SQUARENB]; 105]; BATCH_SIZE3] {
    //const DIM:usize = 16;
    //const BATCHSIZE: usize = 32;// this is not good implementation;
    //let mut x:Tensor<B, DIM, Float> = Tensor::<B, DIM>::zeros(Shape::new([1, 105, SQUARENB]), &B::Device::default());
    let mut x0:[[[f32; SQUARENB]; 105]; BATCH_SIZE3] = [[[0.0; SQUARENB]; 105]; BATCH_SIZE3];
    let limit = str_sfen.len();
    for i in 0..limit {
        let bt = to_board(str_sfen[i], am, cm, ph);
        let mut index:usize = 0;
        for c in 0..COLORNB {
            for pc in 1..PIECENB {
                if pc == NULL as usize {
                    continue;
                }
                let mut bb = bt.bb_piece[c][pc];
                while bb > 0 {
                    let sq: usize = (BOARDMAXINDEX - bb.trailing_zeros()).try_into().unwrap();
                    bb ^= am.abb_mask[sq];
                    x0[i][index][sq] = 1.0;
                }
                index += 1;
            }
            for pc in 1..PIECECANDROP{
                let n_hand = (bt.hand[c] & HANDMASK[pc]) >> HANDREVBIT[pc];
                for _ in 0.. n_hand {
                    for sq in 0..SQUARENB - 1 {
                        x0[i][index][sq] = 1.0;
                    }
                    index += 1;
                }
                index += PIECELIMIT[pc] as usize - n_hand as usize;
            }
        }
        if bt.color == 0 {
            for sq in 0..SQUARENB {
                x0[i][104][sq] = 1.0;
            }
        }
    }

    //let mut x:Tensor<B, DIM, Float> = Tensor::<B, DIM>::zeros(Shape::new([32, 105, SQUARENB]), &B::Device::default());
    //let mut x:Tensor<B, DIM, Float> = Tensor::<B, DIM>::from_data(x0, &B::Device::default());
    //return x.reshape([BATCHSIZE, 105, 9, 9]);
    return x0;
}