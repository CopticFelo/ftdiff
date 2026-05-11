use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, BufReader, BufWriter, Write},
    time::SystemTime,
};

mod compare;
mod ft_scraper;

use compare::Comparator;
use ft_scraper::get_new_map;

fn save_map(order_map: &BTreeMap<u16, String>) {
    let file = File::create("prev.json").unwrap();
    let writer = BufWriter::new(file);
    serde_json::to_writer_pretty(writer, order_map).unwrap();
}

fn load_old_map() -> BTreeMap<u16, String> {
    let file = File::open("prev.json").unwrap();
    let reader = BufReader::new(file);
    let order_map: BTreeMap<u16, String> = serde_json::from_reader(reader).unwrap();
    order_map
}

fn main() {
    let old = load_old_map();
    let new_opt = get_new_map();
    if let Some(new) = new_opt {
        println!("Fulfilment Backlog: {}", new.len());
        let comparator = Comparator { old, new };
        let cleared_orders = comparator.find_cleared_orders();
        println!(
            "Cleared orders ({}): {:?}",
            cleared_orders.len(),
            cleared_orders
        );
        let new_orders = comparator.find_new_orders();
        println!("New orders ({}): {:?}", new_orders.len(), new_orders);

        let net_diff = new_orders.len() as i16 - cleared_orders.len() as i16;
        println!("Net diff: {}", net_diff);

        println!("Avg Time in Queue: {:.2} days", comparator.get_avg_time());

        let metadata = fs::metadata("prev.json").unwrap();
        // let metadata = fs::metadata("queue").unwrap();
        if let Ok(time) = metadata.modified() {
            let current_time = SystemTime::now();
            let hours_passed = current_time.duration_since(time).unwrap().as_secs() as f32 / 3600.0;
            println!("Hours passed since reference: {:.2} hours", hours_passed);
            let clear_velocity = (cleared_orders.len() as f32) / hours_passed;
            println!("Avg fulfil rate: {:.2} orders/hr", clear_velocity);
            let new_orders_velocity = (new_orders.len() as f32) / hours_passed;
            println!("Avg new orders rate: {:.2} orders/hr", new_orders_velocity);
            let net_velocity = clear_velocity - new_orders_velocity;
            if net_velocity > 0.0 {
                println!(
                    "Est. time to clear Queue: {:.2} days",
                    (comparator.new.len() as f32 / net_velocity) / 24.0
                );
            } else {
                println!("Est. time to clear Queue: indeterminate");
            }
        }

        print!(
            "Do you want to use the current state of the queue as a reference in the future? (y/n) "
        );
        let mut ans = String::new();
        io::stdout().flush().expect("ERR");
        io::stdin().read_line(&mut ans).expect("ERR");
        if ans.trim() == "y" {
            save_map(&comparator.new);
        }
    }
}
