use std::io::prelude::*;
use std::fs::File;
use std::str;
use crate::record::Record;

pub struct Data<'a> {
    pub records:[Record<'a>; 30000]
}

impl Data<'_> {
    pub fn read_record_file(file_name: &str, mut ret: Vec<String>)  -> std::io::Result<()>  {
        let mut f = File::open(file_name)?;// 後で修正する。
        //let mut data = vec![];
        //let mut r: Record<'_> = record::Record::new();
        let mut buffer = String::new();
        //let mut str_moves: Vec<&str> = vec![];
        let mut result: i16 = 0;
        let mut ply;
        let mut index: i32 = 0;
        f.read_to_string(&mut buffer)?;
        let mut lines = buffer.lines();
        while let Some(line) = lines.next() {
            let v: Vec<&str> = line.split(',').collect();
            // ここでレコードスタートのフラグ文字列を格納するか？
            let mut i: i16 = 0;
            for e in v {
                //println!("{}", e);
                //r.ply = 19;
                //r.str_moves.push(e);
                if e == "B" {
                    result = crate::color::BLACK.try_into().unwrap();
                    let str_result = "0";
                    ret.push(str_result.to_string());
                    i += 1;
                }
                else if e == "W" {
                    result = crate::color::WHITE.try_into().unwrap();
                    let str_result = "1";
                    ret.push(str_result.to_string());
                    i += 1;
                }
                else if e == "D" {
                    result = 2;// The case of draw.
                    let str_result = "2";
                    ret.push(str_result.to_string());
                    i += 2;
                }
                else {
                    if i == 2 {
                        i += 1
                    } else {
                        //str_moves.push(e);
                        let str_move = e;
                        ret.push(str_move.to_string());
                        i += 1;
                    }       
                }
                //i += 1;
                //let p = r.ply;
            }
            ply = i - 2;
            //let r: Record<'_> = Record{str_moves: str_moves.clone(), result:result, ply: ply};

            //a[index as usize] = r;
            //_rec[0] = r;
            //data.push(r);
            //str_moves.clear();
            //let temp = v[0];
            //println!("{}", temp);
            //println!("{:?}", v);
            //println!("{}", line);
            index += 1;
        }
        let line = lines.next();
        let s: Option<&str> = line;
        //let v: Vec<&str> = "Mary had a little lamb".split(' ').collect();
        //let s :Option<&str> = line;
        //let v: Option<&str> = s.split(',').collect();
        println!("{:?}", line);
        //println!("{:?}", lines);
        Ok(())
    }
}