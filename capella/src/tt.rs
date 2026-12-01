use std::collections::BTreeMap;
use std::sync::RwLock;
pub struct TT<>{
    pub value: RwLock<BTreeMap<u128, f32>>,
    pub color: RwLock<BTreeMap<u128, u8>>,
    pub is_check: RwLock<BTreeMap<u128, bool>>,
    pub r#move: RwLock<BTreeMap<u128, u32>>,
    pub ply: RwLock<BTreeMap<u128, i16>>
}

// ロックの機構が分からなかったので仮にロックなしで実装しておく。
impl TT<> {
    pub fn new()-> Self {
        Self {
            value: RwLock::new(BTreeMap::new()),
            color: RwLock::new(BTreeMap::new()),
            is_check: RwLock::new(BTreeMap::new()),
            r#move: RwLock::new(BTreeMap::new()),
            ply: RwLock::new(BTreeMap::new())
        }
    }
    pub fn store(&mut self, k:u128, v:f32, c:u8, ch:bool, m:u32, p:i16){
        self.value.write().unwrap().insert(k, v);
        self.color.write().unwrap().insert(k, c);
        self.is_check.write().unwrap().insert(k, ch);
        self.r#move.write().unwrap().insert(k, m);
        self.ply.write().unwrap().insert(k, p);
    }
}