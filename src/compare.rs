use std::collections::BTreeMap;

pub struct Comparator {
    pub old: BTreeMap<u16, String>,
    pub new: BTreeMap<u16, String>,
}
impl Comparator {
    pub fn find_cleared_orders(&self) -> Vec<u16> {
        let mut cleared_orders = Vec::new();
        for old_order in &self.old {
            if !self.new.contains_key(old_order.0) {
                cleared_orders.push(*old_order.0);
            }
        }
        cleared_orders
    }
    pub fn find_new_orders(&self) -> Vec<u16> {
        let mut new_orders = Vec::new();
        for new_order in &self.new {
            if !self.old.contains_key(new_order.0) {
                new_orders.push(*new_order.0);
            }
        }
        new_orders
    }
    pub fn get_avg_time(&self) -> f32 {
        let mut sum: f32 = 0.0;
        for order in &self.new {
            sum += Self::get_days(order.1) as f32;
        }
        sum / (self.new.len() as f32)
    }
    fn get_days(interval_str: &str) -> u16 {
        let trim_str = interval_str.trim_start_matches("about ").to_string();
        let num = trim_str.as_str()[0..2].trim_end().parse::<u16>().unwrap();
        if trim_str.split_whitespace().nth(1).unwrap() == "months"
            || trim_str.split_whitespace().nth(1).unwrap() == "month"
        {
            num * 30
        } else if trim_str.split_whitespace().nth(1).unwrap() == "hours"
            || trim_str.split_whitespace().nth(1).unwrap() == "hour"
        {
            num / 24
        } else {
            num
        }
    }
}
