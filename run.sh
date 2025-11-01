#!/usr/bin/env bash


docker stop rehoster
docker rm rehoster
docker build -t rehoster .
docker run -d --name rehoster -p "9999:9999" rehoster

