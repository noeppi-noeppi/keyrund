# keyrund

*keyrund* exclusively grabs an evdev device and translates key-presses into commands. Usage: `keyrund <configuration>`.

The configuration file is a YAML file with the following structure:

- `device` contains the path of an evdev device to bind to. As the usual device names are not stable, it is advised to create a udev rule to map the device to a stable name.
- `leds` contains a mapping from evdev LED names to *LED states*.
- `keys` contains a mapping from evdev keycode names to lists of *key actions*.

An *LED state* is one of `OFF` (constantly off), `LIT` (constantly on) and `INC` (on when keyrund is currently building a partial command).

A *key action* is one of:

- `RST`: reset the current command and arguments.
- `CMD:<command>`: Set `<command>` as the current command.
- `INS:<arg>`: Append `<arg>` to the last argument in the buffer. If there are no arguments yet, append a new empty argument first.
- `NXT`: Append a new empty argument to the buffer unless the last argument is already empty.
- `RUN`: If there is a command set, run it.

Be aware that `CMD` and `RUN` do not clear the arguments. To achieve this, an explicit `RST` is required.

### Example Configuration

```yaml
device: /dev/input/event0
leds:
  LED_NUML: "INC"
  LED_CAPSL: "OFF"
  LED_SCROLLL: "LIT"
keys:
  KEY_NUMLOCK: [ "RST", "CMD:echo" ]
  KEY_KPPLUS: [ "RST", "CMD:perl", "INS:-le", "NXT", "INS:use List::Util qw(sum);print 0 + sum(@ARGV)", "NXT", "INS:--", "NXT" ]
  KEY_KPMINUS: [ "RST", "CMD:echo", "INS:You pressed the minus key.", "RUN", "RST" ]
  KEY_KPASTERISK: [ "RST", "CMD:echo", "INS:You pressed the multiply key.", "RUN", "RST" ]
  KEY_KPSLASH: [ "RST", "CMD:echo", "INS:You pressed the division key.", "RUN", "RST" ]
  KEY_KP0: [ "INS:0" ]
  KEY_KP1: [ "INS:1" ]
  KEY_KP2: [ "INS:2" ]
  KEY_KP3: [ "INS:3" ]
  KEY_KP4: [ "INS:4" ]
  KEY_KP5: [ "INS:5" ]
  KEY_KP6: [ "INS:6" ]
  KEY_KP7: [ "INS:7" ]
  KEY_KP8: [ "INS:8" ]
  KEY_KP9: [ "INS:9" ]
  KEY_KPDOT: [ "NXT" ]
  KEY_KPENTER: [ "RUN", "RST" ]
```
