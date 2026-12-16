#!/usr/bin/env sh
set -eu

# needs to run a sudo

mkdir -p /etc/pitchfork/
echo '[settings.supervisor]
user = "k"

[settings.web]
auto_start = true
bind_port = 3120
bind_address = "0.0.0.0" # make this optional?
' > /etc/pitchfork/config.toml

cat > /etc/pitchfork/registry.toml <<EOF
[namespaces."${KITCHEN_NAME}"]
dir = "${KITCHEN_WORKSPACE}"
EOF

cat /etc/kitchen/daemons/*.toml >> /etc/pitchfork/config.toml
chown k:k /etc/pitchfork/config.toml
