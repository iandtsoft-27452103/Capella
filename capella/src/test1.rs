/*use burn::{
    module::Module, nn::{conv, loss::CrossEntropyLoss}, optim::{AdaptiveNesterovMomentumState, GradientsParams}, prelude::*, tensor::module::conv2d,
};*/
// ANCHOR_END: imports

use burn::{
    grad_clipping::{GradientClipping::{self, Value}, GradientClippingConfig}, module::ParamId, nn::{Initializer::Zeros, Linear, PaddingConfig2d, Relu, Sigmoid, loss::{self, BinaryCrossEntropyLoss, Reduction::Auto}, modules::{BatchNorm, conv::{Conv2d, Conv2dConfig}}}, optim::{SimpleOptimizer, decay::WeightDecayConfig, momentum::MomentumConfig}, prelude::*, record::{DefaultFileRecorder, DoublePrecisionSettings, FileRecorder, NamedMpkBytesRecorder, PrecisionSettings}, serde::{Serialize, Serializer, de::Unexpected::NewtypeStruct}, tensor::{Device, TensorKind, activation::relu, backend}, train::{checkpoint::CheckpointingAction::Save, metric::Adaptor},
};

use burn_autodiff::{NodeId, grads::Gradients, ops::Init};
use burn_backend::{AutodiffBackend, Backend, DeviceId, DeviceOps, tensor::{self, FloatTensor}};
use burn_cuda::CudaDevice;
use burn_optim::{GradientsAccumulator, Optimizer, momentum::MomentumState};
use burn_optim::GradientsParams;
use burn_tch::{LibTorch, LibTorchDevice::{self, Cpu}};
use burn::backend::cuda::Cuda;
use burn::backend::Autodiff;
use burn::nn::loss::CrossEntropyLoss;
use burn::optim::AdaptiveNesterovMomentumState;
use burn::optim::momentum::Momentum;
use burn::optim::Sgd;
use burn::optim::SgdConfig;
use burn::optim::SgdState;
use burn::optim::AdamConfig;
use burn::grad_clipping;
use burn::record::{FullPrecisionSettings, NamedMpkFileRecorder, Record, Recorder, DefaultRecorder};
use burn::module::Module;
use burn::module::AutodiffModule;
use burn::module::Param;
use burn_store::{self, pytorch::pickle_reader::OpCode::Global};
use crate::{bitboard::init, color::{BLACK, WHITE}, common::{HANDMASK, SIGNTABLE}, csa::csa2move, direction::ADIREC, piece::{BISHOP, DRAGON}, sfen::to_sfen};
use crate::CommonMap;
//use burn::backend::Cuda;

use std::{clone, default, io::prelude::*, iter::Flatten, num::FpCategory::Zero, ops::Index, path::PathBuf, sync::{Arc, mpsc::TryRecvError::Empty}, vec};
use std::io::Error;
use std::fs::File;
use std::str;
use crate::atkop::is_attacked;
use crate::atkop::is_pinned_on_king;
use crate::attacks::Attacks;
use crate::board::Board;
use crate::color;
use crate::direction;
use crate::feature;
use crate::record;
use crate::class::make_output_label;
use burn_store::{ModuleSnapshot, SafetensorsStore};
use crate::common::SQUARENB;
use crate::common::PIECENB;
use crate::common::COLORNB;
use crate::genmoves::gen_nocap;
use crate::genmoves::gen_cap;
use crate::genmoves::gen_drop;
use crate::genmoves::gen_evasion;
use crate::piece::KING;
use crate::piece::GOLD;
use crate::piece::EMPTY;
use crate::r#move::from;
use crate::r#move::to;
use crate::r#move::flag_promo;
use crate::r#move::piece_type;
use crate::r#move::cap_piece;
use crate::sfen;
use rand::prelude::*;

/*pub struct MyModule<B: burn::tensor::backend::Backend> {
    // 学習可能パラメータを追加
    weight: Param<Tensor<B, 2>>,
}*/

// ==========================
// 自動微分版 CNN モジュール
// ==========================
#[derive(Debug, Clone)]
pub struct MyCnn<B: AutodiffBackend> {
    conv1: Conv2d<B>,
    bn1: BatchNorm<B>,
    relu: Relu,
    fc: Linear<B>,
}

// ==========================
// 非自動微分版 CNN モジュール
// ==========================
#[derive(Debug, Clone)]
pub struct MyCnnInner<B: Backend> {
    conv1: Conv2d<B>,
    bn1: BatchNorm<B>,
    relu: Relu,
    fc: Linear<B>,
}

pub struct MyModule100<B: burn::tensor::backend::Backend> {
    activation: Relu,
    conv1: Conv2d<B>,
    conv2: Conv2d<B>,
    conv3: Conv2d<B>,
    conv4: Conv2d<B>,
    conv5: Conv2d<B>,
    conv6: Conv2d<B>,
    conv7: Conv2d<B>,
    conv8: Conv2d<B>,
    conv9: Conv2d<B>,
    conv10: Conv2d<B>,
    conv11: Conv2d<B>,
    conv12: Conv2d<B>,
    conv13: Conv2d<B>,
    norm1: BatchNorm<B>,
    norm2: BatchNorm<B>,
    norm3: BatchNorm<B>,
    norm4: BatchNorm<B>,
    norm5: BatchNorm<B>,
    norm6: BatchNorm<B>,
    norm7: BatchNorm<B>,
    norm8: BatchNorm<B>,
    norm9: BatchNorm<B>,
    norm10: BatchNorm<B>,
    norm11: BatchNorm<B>,
    norm12: BatchNorm<B>,
}


//#[derive(Module, Debug)]
#[derive(Module, Debug)]
//pub struct Cnn<T> where T:Backend {

// Policy Network
pub struct MyModule<B: burn::tensor::backend::Backend> {
    activation: Relu,
    conv1: Conv2d<B>,
    conv2: Conv2d<B>,
    conv3: Conv2d<B>,
    conv4: Conv2d<B>,
    conv5: Conv2d<B>,
    conv6: Conv2d<B>,
    conv7: Conv2d<B>,
    conv8: Conv2d<B>,
    conv9: Conv2d<B>,
    conv10: Conv2d<B>,
    conv11: Conv2d<B>,
    conv12: Conv2d<B>,
    conv13: Conv2d<B>,
    norm1: BatchNorm<B>,
    norm2: BatchNorm<B>,
    norm3: BatchNorm<B>,
    norm4: BatchNorm<B>,
    norm5: BatchNorm<B>,
    norm6: BatchNorm<B>,
    norm7: BatchNorm<B>,
    norm8: BatchNorm<B>,
    norm9: BatchNorm<B>,
    norm10: BatchNorm<B>,
    norm11: BatchNorm<B>,
    norm12: BatchNorm<B>,
}

#[derive(Module, Debug)]
// Value Network
pub struct MyModule2<B: burn::tensor::backend::Backend> {
    activation: Relu,
    activation2: Sigmoid,
    conv1: Conv2d<B>,
    conv2: Conv2d<B>,
    conv3: Conv2d<B>,
    conv4: Conv2d<B>,
    conv5: Conv2d<B>,
    conv6: Conv2d<B>,
    conv7: Conv2d<B>,
    conv8: Conv2d<B>,
    conv9: Conv2d<B>,
    conv10: Conv2d<B>,
    conv11: Conv2d<B>,
    conv12: Conv2d<B>,
    conv13: Conv2d<B>,
    linear1: Linear<B>,
    linear2: Linear<B>,
    norm1: BatchNorm<B>,
    norm2: BatchNorm<B>,
    norm3: BatchNorm<B>,
    norm4: BatchNorm<B>,
    norm5: BatchNorm<B>,
    norm6: BatchNorm<B>,
    norm7: BatchNorm<B>,
    norm8: BatchNorm<B>,
    norm9: BatchNorm<B>,
    norm10: BatchNorm<B>,
    norm11: BatchNorm<B>,
    norm12: BatchNorm<B>,
    norm_l1: BatchNorm<B>
}


#[derive(Module, Debug)]
// Value Network2
pub struct MyModule3<B: burn::tensor::backend::Backend> {
    activation: Relu,
    activation2: Sigmoid,
    conv1: Conv2d<B>,
    conv2: Conv2d<B>,
    conv3: Conv2d<B>,
    conv4: Conv2d<B>,
    conv5: Conv2d<B>,
    conv6: Conv2d<B>,
    conv7: Conv2d<B>,
    conv8: Conv2d<B>,
    conv9: Conv2d<B>,
    conv10: Conv2d<B>,
    conv11: Conv2d<B>,
    conv12: Conv2d<B>,
    conv13: Conv2d<B>,
    linear1: Linear<B>,
    linear2: Linear<B>,
    norm1: BatchNorm<B>,
    norm2: BatchNorm<B>,
    norm3: BatchNorm<B>,
    norm4: BatchNorm<B>,
    norm5: BatchNorm<B>,
    norm6: BatchNorm<B>,
    norm7: BatchNorm<B>,
    norm8: BatchNorm<B>,
    norm9: BatchNorm<B>,
    norm10: BatchNorm<B>,
    norm11: BatchNorm<B>,
    norm12: BatchNorm<B>,
    norm_l1: BatchNorm<B>
}

impl<B: burn::tensor::backend::Backend> MyModule<B> {
    pub fn new(device:&B::Device) -> Self {

        Self {
            activation: Relu::new(),
            conv1: nn::modules::conv::Conv2dConfig::new([105, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),
            conv2: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),
            conv3: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv4: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv5: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv6: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv7: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv8: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv9: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv10: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv11: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv12: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv13: nn::modules::conv::Conv2dConfig::new([192, 32], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            norm1: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm2: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm3: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm4: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm5: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm6: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm7: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm8: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm9: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm10: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm11: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm12: nn::modules::norm::BatchNormConfig::new(192).init(device)      
        }
    }
    pub fn forward(&self, x: Tensor<B, 4>) -> Tensor<B, 2, Float> {
        let x = self.conv1.forward(x);
        let x = self.norm1.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv2.forward(x);
        let x = self.norm2.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv3.forward(x);
        let x = self.norm3.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv4.forward(x);
        let x = self.norm4.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv5.forward(x);
        let x = self.norm5.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv6.forward(x);
        let x = self.norm6.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv7.forward(x);
        let x = self.norm7.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv8.forward(x);
        let x = self.norm8.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv9.forward(x);
        let x = self.norm9.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv10.forward(x);
        let x = self.norm10.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv11.forward(x);
        let x = self.norm11.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv12.forward(x);
        let x = self.norm12.forward(x);
        let x = self.activation.forward(x);
        let x: Tensor<B, 4> = self.conv13.forward(x);
        return x.flatten(1, 3);
    }
}

impl<B: burn::tensor::backend::Backend> MyModule2<B> {
    pub fn new(device:&B::Device) -> Self {

        Self {
            activation: Relu::new(),
            activation2: Sigmoid::new(),
            conv1: nn::modules::conv::Conv2dConfig::new([105, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),
            conv2: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),
            conv3: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv4: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv5: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv6: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv7: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv8: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv9: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv10: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv11: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv12: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv13: nn::modules::conv::Conv2dConfig::new([192, 32], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),
            linear1: nn::modules::LinearConfig::new(2592, 256).init(device),
            linear2: nn::modules::LinearConfig::new(256, 2).init(device),
            norm1: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm2: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm3: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm4: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm5: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm6: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm7: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm8: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm9: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm10: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm11: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm12: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm_l1: nn::modules::norm::BatchNormConfig::new(256).init(device)
        }
    }
    pub fn forward(&self, x: Tensor<B, 4>) -> Tensor<B, 2, Float> {
        let x = self.conv1.forward(x);
        let x = self.norm1.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv2.forward(x);
        let x = self.norm2.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv3.forward(x);
        let x = self.norm3.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv4.forward(x);
        let x = self.norm4.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv5.forward(x);
        let x = self.norm5.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv6.forward(x);
        let x = self.norm6.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv7.forward(x);
        let x = self.norm7.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv8.forward(x);
        let x = self.norm8.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv9.forward(x);
        let x = self.norm9.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv10.forward(x);
        let x = self.norm10.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv11.forward(x);
        let x = self.norm11.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv12.forward(x);
        let x = self.norm12.forward(x);
        let x = self.activation.forward(x);
        let x: Tensor<B, 4> = self.conv13.forward(x);
        let x = self.activation.forward(x);
        let x = self.linear1.forward::<2>(x.flatten(1, 3));
        let x = self.norm_l1.forward(x);
        let x = self.linear2.forward(x);
        let x = self.activation2.forward(x);
        return x;
    }
}

impl<B: burn::tensor::backend::Backend> MyModule3<B> {
    pub fn new(device:&B::Device) -> Self {

        Self {
            activation: Relu::new(),
            activation2: Sigmoid::new(),
            conv1: nn::modules::conv::Conv2dConfig::new([105, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),
            conv2: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),
            conv3: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv4: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv5: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv6: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv7: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv8: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv9: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv10: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv11: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv12: nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),  
            conv13: nn::modules::conv::Conv2dConfig::new([192, 32], [3, 3])
            .with_padding(PaddingConfig2d::Same).init(device),
            linear1: nn::modules::LinearConfig::new(2592, 256).init(device),
            linear2: nn::modules::LinearConfig::new(256, 1).init(device),
            norm1: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm2: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm3: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm4: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm5: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm6: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm7: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm8: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm9: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm10: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm11: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm12: nn::modules::norm::BatchNormConfig::new(192).init(device),
            norm_l1: nn::modules::norm::BatchNormConfig::new(256).init(device)
        }
    }

    pub fn forward(&self, x: Tensor<B, 4>) -> Tensor<B, 2, Float> {
        let x = self.conv1.forward(x);
        let x = self.norm1.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv2.forward(x);
        let x = self.norm2.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv3.forward(x);
        let x = self.norm3.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv4.forward(x);
        let x = self.norm4.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv5.forward(x);
        let x = self.norm5.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv6.forward(x);
        let x = self.norm6.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv7.forward(x);
        let x = self.norm7.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv8.forward(x);
        let x = self.norm8.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv9.forward(x);
        let x = self.norm9.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv10.forward(x);
        let x = self.norm10.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv11.forward(x);
        let x = self.norm11.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv12.forward(x);
        let x = self.norm12.forward(x);
        let x = self.activation.forward(x);
        let x: Tensor<B, 4> = self.conv13.forward(x);
        let x = self.linear1.forward::<2>(x.flatten(1, 3));
        let x = self.norm_l1.forward(x);
        let x = self.activation.forward(x);
        let x = self.linear2.forward(x);
        let x = self.activation2.forward(x);
        return x;
    }
}

/*impl <T:Backend> Cnn<T> {
    /*pub fn init(){

    }*/
    pub fn init(device: &T::Device) -> Self {
        let conv1: Conv2d<T> = nn::modules::conv::Conv2dConfig::new([105, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same)
            .init(device);
        let conv2 = nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same)
            .init(device);
        let conv3 = nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same)
            .init(device);
        let conv4 = nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same)
            .init(device);

        let conv5 = nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same)
            .init(device);

        let conv6 = nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same)
            .init(device);

        let conv7 = nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same)
            .init(device);

        let conv8 = nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same)
            .init(device);

        let conv9 = nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same)
            .init(device);

        let conv10 = nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same)
            .init(device);

        let conv11 = nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same)
            .init(device);

        let conv12 = nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3])
            .with_padding(PaddingConfig2d::Same)
            .init(device);

        let conv13 = nn::modules::conv::Conv2dConfig::new([192, 32], [3, 3])
            .with_padding(PaddingConfig2d::Same)
            .init(device);

        //let conv0 = nn::modules::conv::Conv2d

        let norm1 = nn::BatchNormConfig::new(192).init(device);
        let norm2 = nn::BatchNormConfig::new(192).init(device);
        let norm3 = nn::BatchNormConfig::new(192).init(device);
        let norm4 = nn::BatchNormConfig::new(192).init(device);
        let norm5 = nn::BatchNormConfig::new(192).init(device);
        let norm6 = nn::BatchNormConfig::new(192).init(device);
        let norm7 = nn::BatchNormConfig::new(192).init(device);
        let norm8 = nn::BatchNormConfig::new(192).init(device);
        let norm9 = nn::BatchNormConfig::new(192).init(device);
        let norm10 = nn::BatchNormConfig::new(192).init(device);
        let norm11 = nn::BatchNormConfig::new(192).init(device);
        let norm12 = nn::BatchNormConfig::new(192).init(device);
        //let inner:Module<T> = M;

        Self {
            activation: Relu::new(),
            conv1,
            conv2,
            conv3,
            conv4,
            conv5,
            conv6,
            conv7,
            conv8,
            conv9,
            conv10,
            conv11,
            conv12,
            conv13,
            norm1,
            norm2,
            norm3,
            norm4,
            norm5,
            norm6,
            norm7,
            norm8,
            norm9,
            norm10,
            norm11,
            norm12,
            //inner
        }
    }
    
    pub fn forward(&self, x: Tensor<T, 4>) -> Tensor<T, 2, Float> {
        let x = self.conv1.forward(x);
        let x = self.norm1.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv2.forward(x);
        let x = self.norm2.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv3.forward(x);
        let x = self.norm3.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv4.forward(x);
        let x = self.norm4.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv5.forward(x);
        let x = self.norm5.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv6.forward(x);
        let x = self.norm6.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv7.forward(x);
        let x = self.norm7.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv8.forward(x);
        let x = self.norm8.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv9.forward(x);
        let x = self.norm9.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv10.forward(x);
        let x = self.norm10.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv11.forward(x);
        let x = self.norm11.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv12.forward(x);
        let x = self.norm12.forward(x);
        let x = self.activation.forward(x);
        let x = self.conv13.forward(x);
        return x.flatten(1, 3);
        //return x;
    }
}*/

/*pub struct Cnn0 {
    conv1: burn::nn::modules::conv::Conv2dConfig
}

impl Cnn0 {
    pub fn init<B: Backend>(&self, device: &B::Device) -> Cnn0 {
        let conv1 = burn::nn::modules::conv::Conv2dConfig::new([192, 192], [3, 3]).init(device);
        Cnn0 {
            conv1
        }
    }
}*/

// Train Policy Network
pub fn train_child(am: &Attacks, cm: &CommonMap, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB])  -> std::io::Result<()> {
    type MyBackend = Autodiff<Cuda<f32>>;
    //type MyBackend = burn::backend::Autodiff<Cuda>;
    let device = CudaDevice { index: 0 };
    //let device = CudaDevice::default();
    //let device: LibTorchDevice = LibTorchDevice::Cuda(0);
    let mut model: MyModule<MyBackend> = MyModule::new(&device);
    //let mut model = Cnn::<MyBackend>::init(&device);
    let mut loss_func_config = burn::nn::loss::CrossEntropyLossConfig::new();
    let mut loss_func:CrossEntropyLoss<MyBackend>= loss_func_config.init(&device);

    //AutodiffModule<>;
    //let mut opt_config = burn::optim::momentum::MomentumConfig::new();
    //let mut opt_config: SgdConfig;
    //let mut opt_config:Sgd<MyBackend>;
    //let a = opt_config.build();
    /*let optimizer = AdamConfig::new()
    .with_beta_1(0.9)
    .with_beta_2(0.999)
    .with_epsilon(1e-8)
    .with_weight_decay(Some(WeightDecayConfig::new(0.01)))
    .init(MyBackend);*/
    //let mut a = opt_config.init();
        // SGDの設定
    let mut config = SgdConfig::new();
    let mut wdc:WeightDecayConfig = WeightDecayConfig { penalty: (0.0001) };
    let mut mc:MomentumConfig = MomentumConfig { momentum: (0.9), dampening: (0.0), nesterov: (true) };
    let mut gcc:GradientClippingConfig = GradientClippingConfig::Norm((1.0));
    let mut owd = Option::from(wdc);
    let mut omc=  Option::from(mc);
    let mut ogcc = Option::from(gcc);
    let mut optimizer:Sgd<MyBackend> = config.with_weight_decay(owd).with_momentum(omc).with_gradient_clipping(ogcc).build();
    const DIM:usize = 4;
    const TEMPDIM:usize = 3;
    const DIM2:usize = 1;
    const ITERATION_LIMIT:i32 = 12000;
    const BATCH_SIZE: i32 = 32;
    const LR:f64 = 0.003;
    const MSGTHRESHOLD:i16 = 100;

    /*let mut x:Tensor<MyBackend, DIM, Float> = Tensor::<MyBackend, DIM>::zeros(Shape::new([1, 105, 9, 9]), &device);
    let mut y = model.forward(x);
    let v: [i32; 1] = [2591];
    let mut t:Tensor<MyBackend, DIM2, Int> = Tensor::<MyBackend, DIM2, Int>::from_data(v, &device);
    let sh = y.shape();
    let loss = loss_func.forward(y, t);
    let m :u32 = 40628;
    let cl = make_output_label(m);
    println!("{}", sh);
    println!("{}", loss);
    println!("{}", cl);*/

    //load_model(model);
    // エラーは起きていないが未確認
    let mut store = SafetensorsStore::from_file("./model/model.burn");
    let res0 = model.load_from(&mut store);
    //println!("{}", res0(0));
    //let mut loss = loss_func.forward(y, t);
    //config.with_momentum(omc);
    //config.with_gradient_clipping(ogcc);
    //let mut optimizer: Sgd<MyBackend>;
    //optimizer.step(lr, tensor, grad, state);
    //optimizer.step(lr, tensor, grad, state);
    println!("England");
    let mut f = File::open("./files/records3.txt")?;
    let mut data = vec![];
    //let mut r: Record<'_> = record::Record::new();
    let mut buffer = String::new();
    let mut str_moves: Vec<&str> = vec![];
    let mut result: i16 = 0;
    let mut ply;
    let ret = f.read_to_string(&mut buffer);
    let mut lines = buffer.lines();
    while let Some(line) = lines.next() {
        let v: Vec<&str> = line.split(',').collect();
        let mut i: i16 = 0;
        for e in v {
            //println!("{}", e);
            //r.ply = 19;
            //r.str_moves.push(e);
            if e == "B" {
                result = crate::color::BLACK.try_into().unwrap();
                i += 2;
            }
            else if e == "W" {
                result = crate::color::WHITE.try_into().unwrap();
                i += 2;
            }
            else if e == "D" {
                result = 2;// The case of draw.
                i += 2;
            }
            else {
                if i == 2 {
                    i += 1
                } else {
                    str_moves.push(e);
                    i += 1;
                }       
            }
            //i += 1;
            //let p = r.ply;
        }
        ply = i - 3;
        let r: crate::record::Record<'_> = crate::record::Record{str_moves: str_moves.clone(), result:result, ply: ply};
        //rec[0] = r;
        data.push(r);
        str_moves.clear();
        //let temp = v[0];
        //println!("{}", temp);
        //println!("{:?}", v);
        //println!("{}", line);
    }
    let line = lines.next();
    //let _dt = &data[0];
    //let mut str_sfen:String;
    let mut loss_sum = 0.0;
    let mut counter = 0;
    let mut denomi = 0;
    for i in 0..ITERATION_LIMIT {
        let mut str_sfen_vec:Vec<String> = vec!{};
        let mut label_vec:Vec<i32> = vec!{};
        let mut labels :[i32; BATCH_SIZE as usize] = [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0];
        //let mut str_sfen_vec2:Vec<&str> = vec!{};      
        for j in 0..BATCH_SIZE {
            let mut rng = rand::rng();// スレッドローカルRNGを取得
            let record_number = rng.random_range(0..30000);
            let current_record = &data[record_number];
            let temp_ply = current_record.ply;
            let temp_ply2 = rng.random_range(1..temp_ply);
            let current_ply = (temp_ply2 - 1) as usize;
            let mut bt = sfen::to_board("lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1", am, cm, ph);
            for k in 0..current_ply {
                let str_csa_move = current_record.str_moves[k];
                //println!("{}", str_csa_move);
                let current_move = csa2move(&bt, str_csa_move, cm);
                bt.do_move(current_move, am, ph);
            }
            let str_sfen = sfen::to_sfen(&bt, cm);
            str_sfen_vec.push(str_sfen);
            let str_teacher_move = current_record.str_moves[current_ply];
            //println!("{}", str_teacher_move);
            //println!("color={}", bt.color);
            let teacher_move = csa2move(&bt, str_teacher_move, cm);
            let cl = make_output_label(teacher_move) as i32;
            labels[j as usize] = cl;
            //lalbel_vec.push(cl);
            //println!("j=");
            //println!("{}", j);
        }
        let str_refs: Vec<&str> = str_sfen_vec.iter()
            .map(|s| s.as_str()) // String → &str
            .collect();
        //let x:Tensor<MyBackend, 4> = feature::make_input_features(str_refs, am, cm, ph);
        let x0 = feature::make_input_features(str_refs, am, cm, ph);
        let mut x = Tensor::<MyBackend, TEMPDIM>::from_data(x0, &device);
        let x1 =  x.reshape([BATCH_SIZE, 105, 9, 9]);
        let t:Tensor<MyBackend, DIM2, Int> = Tensor::<MyBackend, DIM2, Int>::from_data(labels, &device);
        let mut y = model.forward(x1);
        let mut y2 = y.clone();
        let mut y3 = y.clone();
        //let sh = y.shape();
        //let loss = loss_func.forward(y, t).reshape([1,1]);
        //let loss = loss_func.forward(y, t).reshape([1,1]);
        let loss = loss_func.forward(y, t);
        loss.backward();
        //let mut lb = loss.backward();
        //let gp = GradientsParams::from_grads(lb, &model);
        
        //let gp = GradientsParams::from_module(&mut lb, &model);
        //let lg = loss.grad(&lb);
        //let aaa = loss.backward();
        //let bbb = GradientsParams::from_grads(aaa, &model);
        //let hhhhh = Gradients::from(loss.backward());
        //let bbb = GradientsParams::from_grads(hhhhh, &model);
        //let pid: ParamId = ParamId::new();
        //let ddd = gp.get::<MyBackend, 2>(pid).unwrap();
        //let gp = y3.grad(&lb).unwrap();// ここでエラーで落ちる。
        //let mut grads = GradientsParams::new();
        //grads.register(pid, gp);
        //let grad = gp.get(pid).to_device(&device);
        //let grad = gp.get(pid);
        //let gp = y3.require_grad();
        /*let ccc = GradientsParams::len(&bbb);
        let pid: ParamId = ParamId::new();
        let ddd = bbb.get::<MyBackend, 1>(pid);
        for u in ddd.into_iter() {
            println!("u={}", u);
        }*/
        //let eee = ddd.num_params();
        //println!("grad size={}", ccc);
        //let loss2 = loss.reshape([1,1]);
        //let grads = GradientsParams::from_grads(loss.backward(), &model);
        let lm = loss.clone().mean().into_scalar();
        loss_sum += lm;
        //println!("loss={}", lm);
        //let r = model.to_owned();
        //model = Optimizer<a, MyBackend>::step(&optimizer, LR, model, grads);
        //let grads = GradientsParams::from_params(&mut grads, module, params);
        //let grads2 = loss.backward().get(&loss);
        //Optimizer::step_multi(&mut self, lr, module, grads)
        let mut ms:MomentumState<MyBackend, 2> = MomentumState::new(y2);
        let mut oms = Option::Some((ms));
        let st = SgdState::new(oms);
        let sst = Some(st);
        //optimizer.step(LR, y3,loss, sst);
        //optimizer.step(LR, y3, loss.reshape([1,1]), sst);
        counter += 1;
        if counter == MSGTHRESHOLD {
            denomi += MSGTHRESHOLD;
            let avg_loss = loss_sum / denomi as f32;
            println!("avg_loss={}", avg_loss);
            //loss_sum = 0.0;
            counter = 0;
        }
        //println!("i=");
        //println!("{}", i);
    }
    //let s: Option<&str> = line;
    //let v: Vec<&str> = "Mary had a little lamb".split(' ').collect();
    //let s :Option<&str> = line;
    //let v: Option<&str> = s.split(',').collect();
    //println!("{}", _dt.str_moves[0]);
    //println!("{:?}", line);
    //println!("{:?}", lines);
        // 保存先ファイル
    //let save_path = PathBuf::from("model.pth");


    //model.into_record().save(format!("model")).expect("Failed to save trained model");
    //let rec = model.into_record();
    let res = save_model(model);
    //rintln!("{}", res);
    //let res = save_model(model);
    //let mut store = SafetensorsStore::from_file("model.safetensors");
    //model.save_into(&mut store)?;
    //model.save_file(save_path, &recd);
    //model.save_file(save_path)?;
    //model.save_into(store);
    //let b = model.clone();
    //model.into_record();

    //let a = model.into_record();
    //model.save_file(save_path, &a);
    //let mut store2 = (model as ModuleSnapshot<MyBackend>)();
    //model.save_into(&mut store);
    //<Cnn<Autodiff<burn_fusion::backend::Fusion<burn_cubecl::backend::CubeBackend<cubecl_cuda::runtime::CudaRuntime, f32, i32, u8>>>> as ModuleSnapshot<B>>::save_into::<SafetensorsStore>(&model, &mut store);
    
    //let xx = model.save_file(save_path, recorder);
    //let xxx = model
    //let rec = model.save_file(save_path, NamedMpkBytesRecorder);
    //let rec2 = model.into_record();
    //let rec = model.in
    // --- モデルの保存 ---
    //let model2 = NamedMpkFileRecorder::<FullPrecisionSettings>::default().load<>(save_path, &device);
    //NamedMpkFileRecorder::<FullPrecisionSettings>::default().record(rec2, save_path);
    //let bt = sfen::to_board("4k4/9/9/9/9/9/P1P1P1P1P/9/4K4 b P 1", am, cm, ph);
    //let str_sfen = "lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/9/LNSGKGSNL b - 1";
    //let str_sfen2 = "lnsgkgsnl/1r5b1/ppppppppp/9/9/2P6/PP1PPPPPP/9/LNSGKGSNL w - 1";

    //let mut str_sfen : Vec<&str> = vec!["lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/9/LNSGKGSNL b - 1", "lnsgkgsnl/1r5b1/ppppppppp/9/9/2P6/PP1PPPPPP/9/LNSGKGSNL w - 1"];
    //let tt:Tensor<MyBackend, 4> = feature::make_input_features(str_sfen, am, cm, ph);
    Ok(())
}

// Predict Policy Network
pub fn predict(am: &Attacks, cm: &CommonMap, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB])  -> std::io::Result<()> {
    type MyBackend = Cuda<f32>;
    let device = CudaDevice { index: 0 };
    //let device = CudaDevice::default();
    //let device: LibTorchDevice = LibTorchDevice::Cuda(0);
    let mut model: MyModule<MyBackend> = MyModule::new(&device);
    const DIM:usize = 4;
    const TEMPDIM:usize = 3;
    const DIM2:usize = 1;
    const ITERATION_LIMIT:i32 = 1000;
    const BATCH_SIZE: i32 = 32;
    const LR:f64 = 0.003;
    const MSGTHRESHOLD:i16 = 20;

    let mut store = SafetensorsStore::from_file("./model/model.burn");
    let res0 = model.load_from(&mut store);
    println!("England");
    let mut f = File::open("files/20220403_nhk_hai.txt")?;
    let mut data = vec![];
    //let mut r: Record<'_> = record::Record::new();
    let mut buffer = String::new();
    let mut str_moves: Vec<&str> = vec![];
    let mut result: i16 = 0;
    let mut ply;
    let ret = f.read_to_string(&mut buffer);
    let mut lines = buffer.lines();
    while let Some(line) = lines.next() {
        let v: Vec<&str> = line.split(',').collect();
        let mut i: i16 = 0;
        for e in v {
            if e == "B" {
                result = crate::color::BLACK.try_into().unwrap();
                i += 2;
            }
            else if e == "W" {
                result = crate::color::WHITE.try_into().unwrap();
                i += 2;
            }
            else if e == "D" {
                result = 2;// The case of draw.
                i += 2;
            }
            else {
                if i == 2 {
                    i += 1
                } else {
                    str_moves.push(e);
                    i += 1;
                }       
            }
        }
        ply = i - 3;
        let r: crate::record::Record<'_> = crate::record::Record{str_moves: str_moves.clone(), result:result, ply: ply};
        data.push(r);
        str_moves.clear();
    }
    let rec = &data[0];
    let limit = rec.ply;
    let mut bt = sfen::to_board("lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1", am, cm, ph);
    for j in 0.. limit {
        let s = rec.str_moves[j as usize];
        let m:u32 = csa2move(&bt, s, cm);
        let c = bt.color as usize;
        //let oc: usize = c ^ 1;
        let local_ply = j + 1;
        println!("ply={}", local_ply);
        println!("{}", s);
        let mut moves:Vec<u32> = vec![];
        if is_attacked(&bt, bt.sq_king[c] as i8, c as i8, am) == 0 {
            let no_capture_moves = gen_nocap(&bt, am);
            let capture_moves = gen_cap(&bt, &am);
            let drop_moves = gen_drop(&mut bt, am);
            for v in no_capture_moves {
                moves.push(v);
            }
            for v in capture_moves {
                moves.push(v);
            }
            for v in drop_moves {
                moves.push(v);
            }
            println!("gen normal");
        }
        else
        {
            let evasion_moves = gen_evasion(&mut bt, am, ph);
            for v in evasion_moves {
                moves.push(v);
            }
            println!("gen evasion");
        }
        let mut legal_moves:Vec<u32> = vec![];
        let mut labels:Vec<u16> = vec![];
        for v in moves {
            if is_move_valid(&mut bt, v, am, cm, ph) {
                legal_moves.push(v);
                let cl = make_output_label(v);
                labels.push(cl);
            }
        }
        let mut str_sfen_vec:Vec<String> = vec![];
        let str_sfen = to_sfen(&bt, cm);
        str_sfen_vec.push(str_sfen);
        let str_refs: Vec<&str> = str_sfen_vec.iter()
            .map(|s| s.as_str()) // String → &str
            .collect();
        let mut x0= feature::make_input_features2(str_refs, am, cm, ph);
        let mut x = Tensor::<MyBackend, TEMPDIM>::from_data(x0, &device);
        let x1 =  x.reshape([1, 105, 9, 9]);
        let mut y = model.forward(x1);
        let record_label = make_output_label(m);
        let mut y2 = y.clone().into_data();
        let y3 = y2.clone().into_vec::<f32>();
        let y4 = y3.unwrap_or_default();
        let y5 = y2.clone().into_vec::<f32>();
        let mut record_policy_value:f32 = y4[record_label as usize];
        /*for v in y3.iter() {
            record_policy_value = v[record_label as usize];
        }*/
        println!("{}", record_policy_value);
        let mut policy_values:Vec<f32> = vec![];
        for v in y5.iter() {
            for l in labels.clone() {
                if l == record_label {
                    continue;
                }
                let pv = v[l as usize];
                policy_values.push(pv);
            }
        }
        let mut record_rank = 1;
        for pv in policy_values.clone() {
            if pv > record_policy_value {
                record_rank += 1;
            }
        }
        println!("record_rank = {}", record_rank);
        if record_rank == 1 {
            println!("acc = ○");
        }
        else {
            println!("acc = ×");
        }
        bt.do_move(m, am, ph);
    }
    Ok(())
}

// Train Value Network
pub fn train_child2(am: &Attacks, cm: &CommonMap, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB])  -> std::io::Result<()> {
    type MyBackend = Autodiff<Cuda<f32>>;
    let device = CudaDevice { index: 0 };
    let mut model: MyModule2<MyBackend> = MyModule2::new(&device);
    let mut loss_func_config = burn::nn::loss::BinaryCrossEntropyLossConfig::new();
    let mut loss_func:BinaryCrossEntropyLoss<MyBackend> = loss_func_config.init(&device);
    let mut config = SgdConfig::new();
    let mut wdc:WeightDecayConfig = WeightDecayConfig { penalty: (0.0001) };
    let mut mc:MomentumConfig = MomentumConfig { momentum: (0.9), dampening: (0.0), nesterov: (true) };
    let mut gcc:GradientClippingConfig = GradientClippingConfig::Norm((1.0));
    let mut owd = Option::from(wdc);
    let mut omc=  Option::from(mc);
    let mut ogcc = Option::from(gcc);
    let mut optimizer:Sgd<MyBackend> = config.with_weight_decay(owd).with_momentum(omc).with_gradient_clipping(ogcc).build();
    const DIM:usize = 4;
    const TEMPDIM:usize = 3;
    const DIM2:usize = 2;
    const ITERATION_LIMIT:i32 = 3000;
    const BATCH_SIZE: i32 = 32;
    const LR:f64 = 0.001;
    const MSGTHRESHOLD:i16 = 20;

    // 後で元に戻す
    let mut store = SafetensorsStore::from_file("./model/model_value.burn");
    let res0 = model.load_from(&mut store);
    println!("England");

    let mut f = File::open("files/records15.txt")?;
    let mut data = vec![];
    //let mut r: Record<'_> = record::Record::new();
    let mut buffer = String::new();
    let mut str_moves: Vec<&str> = vec![];
    let mut result: i16 = 0;
    let mut ply;
    let ret = f.read_to_string(&mut buffer);
    let mut lines = buffer.lines();
    while let Some(line) = lines.next() {
        let v: Vec<&str> = line.split(',').collect();
        let mut i: i16 = 0;
        for e in v {
            //println!("{}", e);
            //r.ply = 19;
            //r.str_moves.push(e);
            if e == "B" {
                result = crate::color::BLACK.try_into().unwrap();
                i += 2;
            }
            else if e == "W" {
                result = crate::color::WHITE.try_into().unwrap();
                i += 2;
            }
            else if e == "D" {
                result = 2;// The case of draw.
                i += 2;
            }
            else {
                if i == 2 {
                    i += 1
                } else {
                    str_moves.push(e);
                    i += 1;
                }       
            }
            //i += 1;
            //let p = r.ply;
        }
        ply = i - 3;
        let r: crate::record::Record<'_> = crate::record::Record{str_moves: str_moves.clone(), result:result, ply: ply};
        //rec[0] = r;
        data.push(r);
        str_moves.clear();
        //let temp = v[0];
        //println!("{}", temp);
        //println!("{:?}", v);
        //println!("{}", line);
    }
    //let line = lines.next();
        let mut loss_sum = 0.0;
    let mut counter = 0;
    for i in 0..ITERATION_LIMIT {
        let mut str_sfen_vec:Vec<String> = vec!{};
        let mut label_vec:Vec<i32> = vec!{};
        let mut labels :[[i32; DIM2]; BATCH_SIZE as usize] = [[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0],[0,0]];  
        for j in 0..BATCH_SIZE {
            let mut rng = rand::rng();// スレッドローカルRNGを取得
            let record_number = rng.random_range(0..30000);
            let current_record = &data[record_number];
            let temp_ply = current_record.ply;
            let temp_ply2 = rng.random_range(1..temp_ply);
            let current_ply = (temp_ply2 - 1) as usize;
            let result = current_record.result;
            let mut bt = sfen::to_board("lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1", am, cm, ph);
            for k in 0..current_ply {
                let str_csa_move = current_record.str_moves[k];
                let current_move = csa2move(&bt, str_csa_move, cm);
                bt.do_move(current_move, am, ph);
            }
            let str_sfen = sfen::to_sfen(&bt, cm);
            str_sfen_vec.push(str_sfen);
            //let str_teacher_move = current_record.str_moves[current_ply];
            //let teacher_move = csa2move(&bt, str_teacher_move, cm);
            let mut cl = [0, 0];
            if result == BLACK as i16 {
                cl = [1, 0];
            }
            else if result == WHITE as i16 {
                cl = [0, 1];
            }
            else {
                cl = [0, 0];
            }
            labels[j as usize] = cl;
            //lalbel_vec.push(cl);
            //println!("j=");
            //println!("{}", j);
        }
        let str_refs: Vec<&str> = str_sfen_vec.iter()
            .map(|s| s.as_str()) // String → &str
            .collect();
        //let x:Tensor<MyBackend, 4> = feature::make_input_features(str_refs, am, cm, ph);
        let x0 = feature::make_input_features(str_refs, am, cm, ph);
        let mut x = Tensor::<MyBackend, TEMPDIM>::from_data(x0, &device);
        let x1 =  x.reshape([BATCH_SIZE, 105, 9, 9]);
        let t:Tensor<MyBackend, DIM2, Int> = Tensor::<MyBackend, DIM2, Int>::from_data(labels, &device);
        let mut y = model.forward(x1);
        let mut y2 = y.clone();
        let mut y3 = y.clone();
        //println!("y = ");
        //println!("{}", y);
        //let sh = y.shape();
        let loss = loss_func.forward(y, t).reshape([1,1]);
        //let loss2 = loss.reshape([1,1]);
        let grads = GradientsParams::from_grads(loss.backward(), &model);
        let lm = loss.clone().mean().into_scalar();
        loss_sum += lm;
        //println!("loss={}", lm);
        //let r = model.to_owned();
        //model = Optimizer<a, MyBackend>::step(&optimizer, LR, model, grads);
        //let grads = GradientsParams::from_params(&mut grads, module, params)
        //let grads2 = loss.backward().get(&loss);
        //Optimizer::step_multi(&mut self, lr, module, grads)
        let mut ms:MomentumState<MyBackend, 2> = MomentumState::new(y2);
        let mut oms = Option::Some((ms));
        let st = SgdState::new(oms);
        let sst = Some(st);
        optimizer.step(LR, y3,loss, sst);
        counter += 1;
        if counter == MSGTHRESHOLD {
            let avg_loss = loss_sum / MSGTHRESHOLD as f32;
            println!("avg_loss={}", avg_loss);
            loss_sum = 0.0;
            counter = 0;
        }
        //println!("i=");
        //println!("{}", i);
    }
    //let s: Option<&str> = line;
    //let v: Vec<&str> = "Mary had a little lamb".split(' ').collect();
    //let s :Option<&str> = line;
    //let v: Option<&str> = s.split(',').collect();
    //println!("{}", _dt.str_moves[0]);
    //println!("{:?}", line);
    //println!("{:?}", lines);
        // 保存先ファイル
    //let save_path = PathBuf::from("model.pth");


    //model.into_record().save(format!("model")).expect("Failed to save trained model");
    //let rec = model.into_record();
    let res = save_model2(model);
    //rintln!("{}", res);
    //let res = save_model(model);
    //let mut store = SafetensorsStore::from_file("model.safetensors");
    //model.save_into(&mut store)?;
    //model.save_file(save_path, &recd);
    //model.save_file(save_path)?;
    //model.save_into(store);
    //let b = model.clone();
    //model.into_record();

    //let a = model.into_record();
    //model.save_file(save_path, &a);
    Ok(())
}

// Train Value Network
pub fn train_child3(am: &Attacks, cm: &CommonMap, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB])  -> std::io::Result<()> {
    type MyBackend = Autodiff<Cuda<f32>>;
    let device = CudaDevice { index: 0 };
    let mut model: MyModule3<MyBackend> = MyModule3::new(&device);
    //let mut loss_func_config = burn::nn::loss::confi
    let mut loss_func = burn::nn::loss::MseLoss::new();
    let mut config = SgdConfig::new();
    let mut wdc:WeightDecayConfig = WeightDecayConfig { penalty: (0.0001) };
    let mut mc:MomentumConfig = MomentumConfig { momentum: (0.9), dampening: (0.0), nesterov: (true) };
    let mut gcc:GradientClippingConfig = GradientClippingConfig::Norm((1.0));
    let mut owd = Option::from(wdc);
    let mut omc=  Option::from(mc);
    let mut ogcc = Option::from(gcc);
    let mut optimizer:Sgd<MyBackend> = config.with_weight_decay(owd).with_momentum(omc).with_gradient_clipping(ogcc).build();
    const DIM:usize = 4;
    const TEMPDIM:usize = 3;
    const DIM2:usize = 2;
    const ITERATION_LIMIT:i32 = 3000;
    const BATCH_SIZE: i32 = 32;
    const LR:f64 = 0.001;
    const MSGTHRESHOLD:i16 = 20;

    // 後で元に戻す
    let mut store = SafetensorsStore::from_file("./model/model_value_scalar.burn");
    let res0 = model.load_from(&mut store);
    //println!("England");

    let mut f = File::open("files/records11.txt")?;
    let mut data = vec![];
    //let mut r: Record<'_> = record::Record::new();
    let mut buffer = String::new();
    let mut str_moves: Vec<&str> = vec![];
    let mut result: i16 = 0;
    let mut ply;
    let ret = f.read_to_string(&mut buffer);
    let mut lines = buffer.lines();
    while let Some(line) = lines.next() {
        let v: Vec<&str> = line.split(',').collect();
        let mut i: i16 = 0;
        for e in v {
            //println!("{}", e);
            //r.ply = 19;
            //r.str_moves.push(e);
            if e == "B" {
                result = crate::color::BLACK.try_into().unwrap();
                i += 2;
            }
            else if e == "W" {
                result = crate::color::WHITE.try_into().unwrap();
                i += 2;
            }
            else if e == "D" {
                result = 2;// The case of draw.
                i += 2;
            }
            else {
                if i == 2 {
                    i += 1
                } else {
                    str_moves.push(e);
                    i += 1;
                }       
            }
            //i += 1;
            //let p = r.ply;
        }
        ply = i - 3;
        let r: crate::record::Record<'_> = crate::record::Record{str_moves: str_moves.clone(), result:result, ply: ply};
        //rec[0] = r;
        data.push(r);
        str_moves.clear();
        //let temp = v[0];
        //println!("{}", temp);
        //println!("{:?}", v);
        //println!("{}", line);
    }
    //let line = lines.next();
        let mut loss_sum = 0.0;
    let mut counter = 0;
    for i in 0..ITERATION_LIMIT {
        let mut str_sfen_vec:Vec<String> = vec!{};
        let mut label_vec:Vec<i32> = vec!{};
        let mut labels :[[f32; 1]; BATCH_SIZE as usize] = [[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0],[0.0]];
        for j in 0..BATCH_SIZE {
            let mut rng = rand::rng();// スレッドローカルRNGを取得
            let record_number = rng.random_range(0..30000);
            let current_record = &data[record_number];
            let temp_ply = current_record.ply;
            let temp_ply2 = rng.random_range(1..temp_ply);
            let current_ply = (temp_ply2 - 1) as usize;
            let result = current_record.result;
            let mut bt = sfen::to_board("lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1", am, cm, ph);
            for k in 0..current_ply {
                let str_csa_move = current_record.str_moves[k];
                let current_move = csa2move(&bt, str_csa_move, cm);
                bt.do_move(current_move, am, ph);
            }
            let str_sfen = sfen::to_sfen(&bt, cm);
            str_sfen_vec.push(str_sfen);
            //let str_teacher_move = current_record.str_moves[current_ply];
            //let teacher_move = csa2move(&bt, str_teacher_move, cm);
            let mut cl:f32 = 0.0;
            if result == BLACK as i16 {
                if bt.color == BLACK as u8 {
                    cl = 1.0;
                }
                else if bt.color == WHITE as u8 {
                    cl = 0.0;
                }
            }
            else if result == WHITE as i16 {
                if bt.color == BLACK as u8 {
                    cl = 0.0;
                }
                else if bt.color == WHITE as u8 {
                    cl = 1.0;
                }
            }
            else {
                cl = 0.5;
            }
            labels[j as usize][0] = cl;
            //lalbel_vec.push(cl);
            //println!("j=");
            //println!("{}", j);
        }
        let str_refs: Vec<&str> = str_sfen_vec.iter()
            .map(|s| s.as_str()) // String → &str
            .collect();
        //let x:Tensor<MyBackend, 4> = feature::make_input_features(str_refs, am, cm, ph);
        let x0 = feature::make_input_features(str_refs, am, cm, ph);
        let mut x = Tensor::<MyBackend, TEMPDIM>::from_data(x0, &device);
        let x1 =  x.reshape([BATCH_SIZE, 105, 9, 9]);
        let mut t:Tensor<MyBackend, DIM2, Float> = Tensor::<MyBackend, DIM2, Float>::from_data(labels, &device);
        let mut y = model.forward(x1);
        let mut y2 = y.clone();
        let mut y3 = y.clone();
        //println!("y = ");
        //println!("{}", y);
        //let sh = y.shape();
        //println!("{}", y.shape());
        //println!("{}", t.shape());
        let loss = loss_func.forward_no_reduction(y, t).reshape([BATCH_SIZE,1]);
        //let loss2 = loss.reshape([1,1]);
        let grads = GradientsParams::from_grads(loss.backward(), &model);
        let lm = loss.clone().mean().into_scalar();
        loss_sum += lm;
        //println!("loss={}", lm);
        //let r = model.to_owned();
        //model = Optimizer<a, MyBackend>::step(&optimizer, LR, model, grads);
        //let grads = GradientsParams::from_params(&mut grads, module, params)
        //let grads2 = loss.backward().get(&loss);
        //Optimizer::step_multi(&mut self, lr, module, grads)
        let mut ms:MomentumState<MyBackend, 2> = MomentumState::new(y2);
        let mut oms = Option::Some((ms));
        let st = SgdState::new(oms);
        let sst = Some(st);
        optimizer.step(LR, y3,loss, sst);
        counter += 1;
        if counter == MSGTHRESHOLD {
            let avg_loss = loss_sum / MSGTHRESHOLD as f32;
            println!("avg_loss={}", avg_loss);
            loss_sum = 0.0;
            counter = 0;
        }
        //println!("i=");
        //println!("{}", i);
    }
    //let s: Option<&str> = line;
    //let v: Vec<&str> = "Mary had a little lamb".split(' ').collect();
    //let s :Option<&str> = line;
    //let v: Option<&str> = s.split(',').collect();
    //println!("{}", _dt.str_moves[0]);
    //println!("{:?}", line);
    //println!("{:?}", lines);
        // 保存先ファイル
    //let save_path = PathBuf::from("model.pth");


    //model.into_record().save(format!("model")).expect("Failed to save trained model");
    //let rec = model.into_record();
    let res = save_model3(model);
    //rintln!("{}", res);
    //let res = save_model(model);
    //let mut store = SafetensorsStore::from_file("model.safetensors");
    //model.save_into(&mut store)?;
    //model.save_file(save_path, &recd);
    //model.save_file(save_path)?;
    //model.save_into(store);
    //let b = model.clone();
    //model.into_record();

    //let a = model.into_record();
    //model.save_file(save_path, &a);
    Ok(())
}

pub fn save_model(model: MyModule<Autodiff<Cuda>>) ->Result<(), Box<dyn std::error::Error>>{
    //let rec = model.save_file("model.burn", &NamedMpkFileRecorder<Cuda>);
    // この状態だと、ファイルが既存の場合上書きされない
    let mut store = SafetensorsStore::from_file("./model/model2.burn");
    model.save_into(&mut store)?;
    Ok(())
}

pub fn save_model2(model: MyModule2<Autodiff<Cuda>>) ->Result<(), Box<dyn std::error::Error>>{
    //let rec = model.save_file("model.burn", &NamedMpkFileRecorder<Cuda>);
    // この状態だと、ファイルが既存の場合上書きされない
    let mut store = SafetensorsStore::from_file("./model/model_value2.burn");
    model.save_into(&mut store)?;
    Ok(())
}

pub fn save_model3(model: MyModule3<Autodiff<Cuda>>) ->Result<(), Box<dyn std::error::Error>>{
    //let rec = model.save_file("model.burn", &NamedMpkFileRecorder<Cuda>);
    // この状態だと、ファイルが既存の場合上書きされない
    let mut store = SafetensorsStore::from_file("./model/model_value_scalar2.burn");
    model.save_into(&mut store)?;
    Ok(())
}

pub fn load_model(mut model: MyModule<Autodiff<Cuda>>) ->Result<(), Box<dyn std::error::Error>>{
    //let rec = model.save_file("model.burn", &NamedMpkFileRecorder<Cuda>);
    let mut store = SafetensorsStore::from_file("./model/model.burn");
    model.load_from(&mut store)?;
    //model.save_into(&mut store)?;
    Ok(())
}

pub fn is_move_valid(bt: &mut Board, m: u32, am: &Attacks, cm: &CommonMap, ph: &[[[u128; SQUARENB]; PIECENB]; COLORNB]) -> bool {
    let ifrom = from(m);
    let ito = to(m);
    let pc = piece_type(m);
    let cap_pc = cap_piece(m);
    let flag_promo = flag_promo(m);
    if ifrom > SQUARENB as u32 + BISHOP as u32 {
        return false;
    }
    if ifrom >= SQUARENB as u32 {
        if bt.hand[bt.color as usize] & HANDMASK[pc as usize] == 0 {
            return false;
        }
    }
    else {
        if pc != i8::abs(bt.board[ifrom as usize]) as u32 {
            return false;
        }
    }
    // if ito > SQUARENB as u32 {
    if ito >= SQUARENB as u32 {
        return false;
    }
    if pc == 0 || pc > DRAGON as u32 {
        return false;
    } 
    if bt.color == 0 && ifrom < SQUARENB as u32 && bt.board[ifrom as usize] < 0 {
        return false;
    }
    if bt.color == 1 && ifrom < SQUARENB as u32 && bt.board[ifrom as usize] > 0 {
        return false;
    }
    if cap_pc != 0 && bt.board[ito as usize] as u32 != (SIGNTABLE[bt.color as usize] * cap_pc as i8) as u32 {
        return false;
    }
    if bt.board[ito as usize] != 0 {
		if bt.color == 0 && bt.board[ito as usize] > 0 {
            return false;
        }
		if bt.color == 1 && bt.board[ito as usize] < 0 {
            return false;
        }
	}
    if pc as i8 >= KING && flag_promo > 0 {
        // this pc is cannot promote
        return false;
    }
    if pc as i8 == GOLD && flag_promo > 0 {
        // gold promote
        return false;
    }
    if cap_pc as i8 == KING {
        // king capture
        return false;
    }

    bt.do_move(m, am, ph);
    let c = bt.color ^ 1;
    if is_attacked(bt, bt.sq_king[c as usize] as i8, c as i8, am) > 0 {
        // discovered check
        bt.undo_move(m, am);
        return false;
    }
    if ifrom < SQUARENB as u32 {
        let idirec = ADIREC[ifrom as usize][ito as usize];
        if is_pinned_on_king(bt, ifrom as i8, idirec, c as i8, am) > 0 {
            // move of pinned piece
            bt.undo_move(m, am);
            return false;
        }
    }
    else {
        if cap_pc != EMPTY as u32 {
            // drop piece but capture
            bt.undo_move(m, am);
            return false;
        }
    }
    bt.undo_move(m, am);
    return true;
}
/*pub fn train_policy() {
    let b = burn_backend::DeviceId::new(0, 0);
    let x:burn::backend::cuda::CudaDevice;
    type MyBackend = Autodiff<Cuda>;
    let mut model: Cnn<MyBackend>;
    println!("England");
}*/