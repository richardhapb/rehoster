#!/bin/bash
set -e

iptables -A INPUT -p tcp -d 127.0.0.0/8 -j ACCEPT
iptables -t nat -A PREROUTING -p tcp --dport 8001 -j REDIRECT --to-port 9999
iptables -t nat -A PREROUTING -p tcp --dport 5432 -j REDIRECT --to-port 9998
iptables -t nat -A PREROUTING -p tcp --dport 6379 -j REDIRECT --to-port 9997
iptables -t nat -A PREROUTING -p tcp --dport 6380 -j REDIRECT --to-port 9996
   
echo "iptables configured, starting proxy..."

exec /usr/local/bin/rehoster proxy
