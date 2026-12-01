use ort::environment::Environment;
use ort::session::Session;
use ort::ep::CUDA;
use ort::ep::ExecutionProvider;
use ort::ep::ExecutionProviderDispatch;
use ort::session::builder::AutoDevicePolicy;
use ort::session::builder::GraphOptimizationLevel;
use ort::sys::OrtHardwareDeviceType::OrtHardwareDeviceType_GPU;
use ort::value::TensorRef;
use ndarray::Array4;
use std::error::Error;
use std::path::Path;
use crate::env::get_env;

pub fn test0() -> ort::Result<Environment> {
    let env = get_env()?;
    Ok(env)
}

pub fn test_parent() -> Result<(), Box<dyn Error>> {
    let model_path = "./model/model.onnx";
    let flag = Path::new(model_path).exists();
    let env = test0()?;
    // 2. モデルファイルを読み込み
    let mut sb = Session::builder(&env)?;
    let p: AutoDevicePolicy = AutoDevicePolicy::PreferGPU;
    let mut sss = sb.with_auto_device(p)?.with_optimization_level(GraphOptimizationLevel::Level3)?;
    let mut ssss = sss.commit_from_file(model_path).unwrap();
    let input = ndarray::Array4::<f32>::zeros((1, 105, 9, 9));
    let mut y = ssss.run(ort::inputs![TensorRef::from_array_view(&input)?])?;
    //let y2 = y[0].view();
    //println!("{:?}", y[0].view());
    let y3 = y[0].try_extract_tensor::<f32>()?;
    let y4 = y3.1;
    let y5 = y4.len();
    let y6 = y4[200];
    println!("{}", y5);
    println!("{}", y6);
    //let mut y2 = y["output"].try_extract_tensor::<f32>()?;
    //let y3 = y2.0;    //let mut epd = ExecutionProviderDispatch::
    println!("nwo sting");
    Ok(())
}