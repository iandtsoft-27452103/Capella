use std::io::prelude::*;
use std::fs::File;
use std::str;
use crate::record;
use crate::color;
use crate::record::Record;

// CSAのmoveをParseする処理は未実装
pub fn read_record_file() -> std::io::Result<()>{
    let mut f = File::open("files/records0.txt")?;
    let mut data = vec![];
    //let mut r: Record<'_> = record::Record::new();
    let mut buffer = String::new();
    let mut str_moves: Vec<&str> = vec![];
    let mut result: i16 = 0;
    let mut ply;
    f.read_to_string(&mut buffer);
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
        let r: Record<'_> = Record{str_moves: str_moves.clone(), result:result, ply: ply};
        //_rec[0] = r;
        data.push(r);
        str_moves.clear();
        //let temp = v[0];
        //println!("{}", temp);
        //println!("{:?}", v);
        //println!("{}", line);
    }
    let line = lines.next();
    let _dt = &data[0];
    let s: Option<&str> = line;
    //let v: Vec<&str> = "Mary had a little lamb".split(' ').collect();
    //let s :Option<&str> = line;
    //let v: Option<&str> = s.split(',').collect();
    println!("{}", _dt.str_moves[0]);
    println!("{:?}", line);
    //println!("{:?}", lines);
    Ok(())
}
