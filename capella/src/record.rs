pub struct Record<'a> {
    pub str_moves:Vec<&'a str>,
    //moves
    pub result :i16,
    pub ply :i16
}

impl Record <'_>{
    pub fn new()-> Self {
        Self {
            str_moves: [].to_vec(),
            result: 0,
            ply: 0,
        }
    }
}