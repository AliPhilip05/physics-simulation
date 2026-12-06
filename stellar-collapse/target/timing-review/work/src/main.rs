mod simulation;
mod view;

use macroquad::prelude::*;
use simulation::Simulation;

const FIXED_DT: f64 = 0.01;

fn window_conf() -> Conf {
    Conf {
        window_title: "Physics Simulation | Timing Measurement".to_owned(),
        window_width: 1000,
        window_height: 700,
        window_resizable: true,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut simulation = Simulation::default();
    let mut accumulator: f64 = 0.0;
    let review_root = std::path::Path::new("/Users/aliphilip/Projects/Physics Simulation/target/timing-review");
    let review_delay_ms: u64 = std::fs::read_to_string(review_root.join("delay-ms.txt"))
        .unwrap().trim().parse().unwrap();
    let review_output = review_root.join(format!("results-{}.json", review_delay_ms));
    let review_start = std::time::Instant::now();
    let mut review_frames: u64 = 0;
    let mut review_updates: u64 = 0;
    let mut review_counts = std::collections::BTreeMap::<u32, u64>::new();
    simulation.paused = false;
    loop {
        let mut steps_this_frame: u32 = 0;
        if !simulation.paused {
            accumulator += f64::from(get_frame_time());
            while accumulator >= FIXED_DT {
                steps_this_frame += 1;
                simulation.step(FIXED_DT);
                accumulator -= FIXED_DT;
            }
        }

        if is_key_pressed(KeyCode::Escape) {
            break;
        }
       // NOTE: This will add a delay of 0.5 seconds to the program
       // std::thread::sleep(std::time::Duration::from_millis(50)); 

        review_frames += 1;
        review_updates += u64::from(steps_this_frame);
        *review_counts.entry(steps_this_frame).or_default() += 1;
        let review_wall = review_start.elapsed().as_secs_f64();
        if review_wall >= 10.0 {
            let histogram = review_counts.iter()
                .map(|(updates, frames)| format!("\"{}\":{}", updates, frames))
                .collect::<Vec<_>>().join(",");
            let result = format!(
                "{{\"delay_ms\":{},\"fixed_dt\":{},\"wall_seconds\":{:.9},\"simulated_seconds\":{:.9},\"frames\":{},\"updates\":{},\"updates_per_frame\":{{{}}}}}\n",
                review_delay_ms, FIXED_DT, review_wall, simulation.elapsed,
                review_frames, review_updates, histogram
            );
            std::fs::write(&review_output, result).unwrap();
            break;
        }
        if review_delay_ms > 0 {
            std::thread::sleep(std::time::Duration::from_millis(review_delay_ms));
        }
        view::draw(&simulation, steps_this_frame);
        next_frame().await;
    }
}
