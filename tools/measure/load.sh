#!/bin/sh
# What else runs on this computer while a time is taken (#328): the load, and the programs that use a processor.
# Only names of programs are printed, no folders. Usage: sh tools/measure/load.sh. Original script.
date -u +%Y-%m-%dT%H:%M:%SZ
echo "processors: $(nproc)"
cut -d' ' -f1-3 /proc/loadavg
ps -eo pcpu,comm --sort=-pcpu | awk 'NR == 1 || $1 >= 5.0' | head -n 12
