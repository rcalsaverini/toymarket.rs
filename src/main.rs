mod agent;
mod market;

fn main() {
    let mut market = market::market::Market::new(|volume| 1e-2 * volume - 1e-6 * volume * volume);
    market.agents.populate_market(100, 1000);

    for _ in 0..5000 {
        market.tick();
        println!("{:?}", market.history.last().unwrap());
        market.agents.learn(&market.history);
    }
}
