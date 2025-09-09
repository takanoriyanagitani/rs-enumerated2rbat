#!/bin/sh

export RAW_INTEGERS_LE="./sample.d/integers.le.dat"

geninput(){
	echo generating the input file...

	mkdir -p "./sample.d"

	printf '\0\0\0\0' > "${RAW_INTEGERS_LE}"

	printf '\1\0\0\0' >> "${RAW_INTEGERS_LE}"
	printf '\0\1\0\0' >> "${RAW_INTEGERS_LE}"
	printf '\0\0\1\0' >> "${RAW_INTEGERS_LE}"
	printf '\0\0\0\1' >> "${RAW_INTEGERS_LE}"
}

test -f "${RAW_INTEGERS_LE}" || geninput

./enumerated2rbat
