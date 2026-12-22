use std::error::Error;
use std::process::ExitCode;
use unillm_inference::{ExecutionProfile, HostCapabilities};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => {
            println!(
                "UniLLM scaffold: model, training, and inference commands are not implemented."
            );
            Ok(())
        }
        Some("hardware") => report_hardware(&args[1..]),
        Some("--help" | "-h") => {
            println!(
                "Usage: unillm-cli hardware [--profile <ultra-low-memory|balanced|max-performance|mobile>]"
            );
            Ok(())
        }
        Some(command) => Err(format!("unknown command: {command}").into()),
    }
}

fn report_hardware(args: &[String]) -> Result<(), Box<dyn Error>> {
    let profile = profile_from_args(args)?;
    let host = HostCapabilities::detect()?;
    let limits = profile.limits(&host)?;

    println!("os={}", host.os_name);
    println!("architecture={}", host.architecture);
    println!("logical_cores={}", host.logical_cores);
    println!("total_memory_bytes={}", host.total_memory_bytes);
    println!("available_memory_bytes={}", host.available_memory_bytes);
    println!("profile={}", profile_name(profile));
    println!("memory_budget_bytes={}", limits.memory_budget_bytes);
    println!("max_context_tokens={}", limits.max_context_tokens);
    println!("max_batch_size={}", limits.max_batch_size);
    println!("worker_threads={}", limits.worker_threads);
    println!("selected_backend=cpu");
    println!("gpu_acceleration=unavailable (no GPU backend enabled in this build)");
    println!("privacy=local system information only; no network access");
    Ok(())
}

fn profile_from_args(args: &[String]) -> Result<ExecutionProfile, Box<dyn Error>> {
    let profile_name = match args {
        [] => std::env::var("UNILLM_PROFILE").unwrap_or_else(|_| "balanced".to_owned()),
        [flag, name] if flag == "--profile" => name.clone(),
        _ => return Err("expected no arguments or --profile <name>".into()),
    };

    match profile_name.as_str() {
        "ultra-low-memory" => Ok(ExecutionProfile::UltraLowMemory),
        "balanced" => Ok(ExecutionProfile::Balanced),
        "max-performance" => Ok(ExecutionProfile::MaxPerformance),
        "mobile" => Ok(ExecutionProfile::Mobile),
        _ => Err(format!("unknown execution profile: {profile_name}").into()),
    }
}

fn profile_name(profile: ExecutionProfile) -> &'static str {
    match profile {
        ExecutionProfile::UltraLowMemory => "ultra-low-memory",
        ExecutionProfile::Balanced => "balanced",
        ExecutionProfile::MaxPerformance => "max-performance",
        ExecutionProfile::Mobile => "mobile",
    }
}
