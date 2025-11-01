#!/bin/bash
set -e

# Redirect all TCP traffic to port 9999, except traffic to Docker networks
iptables -t nat -A OUTPUT -p tcp -d 127.0.0.0/8 -j RETURN
iptables -t nat -A OUTPUT -p tcp -d 172.16.0.0/12 -j RETURN
iptables -t nat -A OUTPUT -p tcp -j REDIRECT --to-ports 9999

echo "iptables configured, starting proxy..."

exec /usr/local/bin/rehoster proxy
