use std::env;

fn design_gpl(h: f64, tw: f64, tf: f64) {
    let plate_thichnesses = vec![
        6.0, 9.0, 12.0, 16.0, 19.0, 22.0, 25.0, 28.0, 32.0, 36.0, 40.0,
    ];

    let thickness: f64 = (|| {
        for t in plate_thichnesses {
            if t >= tw {
                return t;
            }
        }

        panic!("tw > 40");
    })();

    let pitch = 60.0;
    let rate = 0.7;
    let edge = 80.0;

    let n = f64::round((h * rate - edge) / pitch) as i32 + 1;

    println!("h: {}, tw: {}, tf: {}", h, tw, tf);
    println!(
        "GPL-{} Bolt{}@{}(h={})",
        thickness,
        n,
        pitch,
        (n - 1) as f64 * pitch + edge
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 4 {
        panic!("Usage: gpl-designer h tw tf");
    }

    let h = args[1].parse::<f64>().unwrap();
    let tw = args[2].parse::<f64>().unwrap();
    let tf = args[3].parse::<f64>().unwrap();

    design_gpl(h, tw, tf);
}
