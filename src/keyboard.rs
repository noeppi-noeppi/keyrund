use crate::config::{Config, KbAction, KbKey, KbLed, LedState};
use evdev::{Device, EventStream, EventSummary, InputEvent, LedEvent};
use std::io;
use std::process::Stdio;
use tokio::process::{Child, Command};
use tracing::{debug, error, info, warn};

struct State {
    cmd: Option<String>,
    argv: Vec<String>
}

pub(crate) async fn monitor_device(config: &Config, device: Device) -> Result<(), io::Error> {
    match do_monitor_device(config, device).await {
        Ok(ok) => Ok(ok),
        Err(err) => match err.raw_os_error() {
            Some(libc::ENODEV) => {
                warn!("Device connection lost.");
                Ok(())
            },
            _ => Err(err)
        }
    }
}

async fn do_monitor_device(config: &Config, device: Device) -> Result<(), io::Error> {
    info!("Connected to device {}", device.physical_path().unwrap_or(config.device.as_str()));
    let mut state = State { cmd: None, argv: vec![] };
    let default_key_actions: Vec<KbAction> = vec![];
    let mut events: EventStream = device.into_event_stream()?;
    update_leds(config, &mut events, &state)?;
    loop {
        let event = events.next_event().await?;
        match event.destructure(){
            EventSummary::Key(_, key, 1) => {
                debug!("Key press detected: {:?}", key);
                let key_actions: &Vec<KbAction> = config.keys.get(&KbKey { code: key }).unwrap_or(&default_key_actions);
                for action in key_actions {
                    apply_action(&mut state, action);
                }
                update_leds(config, &mut events, &state)?;
            }
            EventSummary::Led(_, _, _) => update_leds(config, &mut events, &state)?,
            _ => {}
        }
    }
}

fn apply_action(state: &mut State, action: &KbAction) {
    match action {
        KbAction::Reset => {
            state.cmd = None;
            state.argv = vec![];
        },
        KbAction::Command { cmd } => {
            state.cmd = Some(cmd.to_string())
        },
        KbAction::Next => {
            if state.argv.last().is_none_or(|arg| !arg.is_empty()) {
                state.argv.push("".to_string())
            }
        }
        KbAction::Insert { arg } => match state.argv.last_mut() {
            None => state.argv.push(arg.to_string()),
            Some(last) => *last = format!("{}{}", last, arg),
        }
        KbAction::Run => match &state.cmd {
            None => {},
            Some(exe) => {
                let argv: &[String] = if state.argv.last().is_some_and(|arg| arg.is_empty()) { &state.argv[0..state.argv.len() - 1] } else { &state.argv };
                debug!("Running command: {} {}", exe, argv.join(" "));
                let result: io::Result<Child> = Command::new(exe)
                    .args(argv)
                    .stdin(Stdio::null())
                    .spawn();
                match result {
                    Ok(mut handle) => {
                        let exe_copy: String = exe.clone();
                        tokio::spawn(async move {
                            match handle.wait().await {
                                Ok(status) if !status.success() => warn!("Command failed: {}", exe_copy),
                                Ok(_) => {},
                                Err(err) => error!("Failed to wait for command: {err}")
                            }
                        });
                    },
                    Err(err) => error!("Failed to fork command: {err}")
                }
            }
        }
    }
}

fn update_leds(config: &Config, events: &mut EventStream, state: &State) -> Result<(), io::Error> {
    let ev = led_events(config, events.device(), state);
    events.device_mut().send_events(&ev)?;
    Ok(())
}

fn led_events(config: &Config, device: &Device, state: &State) -> Vec<InputEvent> {
    match device.supported_leds() {
        None => vec![],
        Some(all_leds) => {
            let mut events: Vec<InputEvent> = vec![];
            for led in all_leds {
                let led_state: &LedState = config.leds.get(&KbLed { code: led }).unwrap_or(&LedState::Off);
                let lit: bool = match led_state {
                    LedState::On => true,
                    LedState::Off => false,
                    LedState::CommandIndicator => state.cmd.is_some()
                };
                events.push(LedEvent::into(LedEvent::new(led, if lit {1} else {0})))
            }
            events
        }
    }
}
