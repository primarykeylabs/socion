use std::{
    env,
    error::Error,
    io::{self, Write},
    process::ExitCode,
};

use socion::World;

const USAGE: &str = "\
Usage: socion-host [--withdraw | --help]

Run the deterministic follow demo.
  --withdraw    Withdraw Emma's pending follow request at 17:51.
  -h, --help    Show this help.
";

const WITHDRAWAL_MINUTE: u64 = 17 * 60 + 51;
const RESPONSE_MINUTE: u64 = 17 * 60 + 53;

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let first = args.next();
    let mut stdout = io::stdout().lock();
    let withdraw = match (first.as_deref(), args.next()) {
        (None, None) => false,
        (Some(arg), None) if arg == "--withdraw" => true,
        (Some(arg), None) if arg == "--help" || arg == "-h" => {
            return match write!(stdout, "{USAGE}").and_then(|()| stdout.flush()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    let _ = writeln!(io::stderr().lock(), "Could not write help. {error}");
                    ExitCode::FAILURE
                }
            };
        }
        _ => {
            let _ = write!(io::stderr().lock(), "Invalid arguments.\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };

    match run_demo(withdraw, &mut stdout) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "Could not run the demo. {error}");
            ExitCode::FAILURE
        }
    }
}

fn run_demo(withdraw: bool, stdout: &mut impl Write) -> Result<(), Box<dyn Error>> {
    let mut world = World::demo();
    writeln!(
        stdout,
        "{} Deterministic demo with {} people and 2 scripted actors (Emma and Alex).",
        time(world.now()),
        world.population()
    )?;

    if withdraw {
        world.advance_to(WITHDRAWAL_MINUTE)?;
        if !world.withdraw() {
            return Err("Emma has no pending follow request at 17:51.".into());
        }
    }
    world.advance_to(RESPONSE_MINUTE)?;

    for record in world.history() {
        writeln!(stdout, "{} {}", time(record.minute), record.event)?;
    }

    let outcome = if world.is_following() {
        "Emma follows Alex"
    } else {
        "Emma does not follow Alex"
    };
    writeln!(
        stdout,
        "{} {outcome} at the end of the demo.",
        time(world.now())
    )?;
    stdout.flush()?;
    Ok(())
}

fn time(minute: u64) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}
