pub struct Node {
    pub color: u8,
    pub parent_index : u32,
    pub this_index : u32,
    pub trial_count: u32,
    pub playout_count: u32,
    pub win_count: u32,
    pub draw_count: u32,
    pub lost_count: u32,
    pub eval_count: u32,
    pub win_rate_sum: f32,
    pub lost_rate_sum: f32,
    pub is_leaf: bool,
    pub child_indexes: Vec<u32>,
    pub m: u32,
    pub policy_result:f32,
}

impl Node {
    pub fn new()-> Self {
        Self {
            color: 0,
            parent_index: u32::MAX,
            this_index: u32::MAX,
            trial_count: 0,
            playout_count: 0,
            win_count: 0,
            draw_count: 0,
            lost_count: 0,
            eval_count: 0,
            win_rate_sum: 0.0,
            lost_rate_sum: 0.0,
            is_leaf: true,
            child_indexes: vec![],
            m: 0,
            policy_result: 0.0,
        }
    }
}