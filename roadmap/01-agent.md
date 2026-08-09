# Compatability:
## Distro:
- Rocky linux 9 and above
- Alma linux 9 and above
- Redhat linux 9 and above
- Ubunutu 2204 and abovve
- Debian 12 and above
- Maybe opensource
## Archetectures: 
- X86-64
- Aarch64

## Testing
- figure out easy way to test across all
- - Perhaps github pipeline to own server

# License
TODO: find best license type before pushing initial commig

# Logger
- Basic logger to files + a log rotate template
- Collector for Zabbix + template
- Collector for Prometheus + template

## log levels:
- debug
- info
- warning
- error
- critical

# settings
- ??
# cli
- boot
- reload rules
- reload bpf

# daemon
- Systemd
- Catch critical with lambda and send signal to place x?

## Boot
- Preflight check if already running
- Requrements, check if meet kernel + system settings
- check if bpf programs are already mounted
- Mount bpf programs
- register rules in memory
- test communication to data collector


# Documentation
- Perhaps start with gitbook?
