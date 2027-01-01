//! Measure a finite demo run, including any delay processing the final sample.
use socion::World;
use socion_host::{PacedWorld, Rate};
use std::{
    thread,
    time::{Duration, Instant},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut world = World::demo();
    let start = 14 * 60 + 28;
    world.advance_to(start)?;
    let mut host = PacedWorld::new(world, Rate::Thousand);
    let timer = Instant::now();
    while host.world().now() < 17 * 60 + 53 {
        thread::sleep(Duration::from_millis(10));
        host.advance(timer.elapsed())?;
    }
    let seconds = timer.elapsed().as_secs_f64();
    let minutes = host.world().now() - start;
    let achieved = minutes as f64 * 60.0 / seconds;
    println!(
        "Requested 1000x, achieved {achieved:.2}x over {minutes} virtual minutes in {seconds:.3}s."
    );
    Ok(())
}
