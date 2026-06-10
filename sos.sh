#!/bin/bash
echo "STARTING"
PATH=/usr/sbin:/usr/bin:/sbin:/bin

while true; do
	ipNow=$(hostname -I | awk '{print $1}')
	if [ -n "$ipNow" ]; then
		break
	fi
	sleep 1
done

python -m http.server 1979 --directory files/ &
#ipNow=$(hostname -I | awk '{print $1}')
echo $ipNow

while true; do
	echo "SOS"
	echo "BEGIN TRANSMISSION | FTL guidance computer damaged {next_hop -> 13% Success} ADVISORY DO NOT ENGAGE IID | DIAGNOSTIC <channel-1979> {DUMPED http://$ipNow:1979/alcubierre_fw-0.8.3p.sqsh} | END TRANSMISSION" | nc -w 1 -b -u 255.255.255.255 505
	sleep 2
done
 
