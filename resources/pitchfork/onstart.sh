#!/usr/bin/env sh
set -eu

# needs to run a sudo

mkdir -p /etc/pitchfork/
cat  > /etc/pitchfork/config.toml << EOF
[settings.supervisor]
user = "${KITCHEN_USER}"

[settings.web]
auto_start = true
bind_port = 3120
bind_address = "0.0.0.0" # make this optional/put behind tailscale auth?
EOF

mkdir -p /home/${KITCHEN_USER}/.config/pitchfork
cat > /home/${KITCHEN_USER}/.config/pitchfork/registry.toml <<EOF
[namespaces."${KITCHEN_NAME}"]
dir = "${KITCHEN_WORKSPACE}"
EOF

cat /etc/kitchen/daemons/*.toml >> /etc/pitchfork/config.toml
chown k:k /etc/pitchfork/config.toml
chown k:k -R /home/${KITCHEN_USER}/.config/pitchfork
