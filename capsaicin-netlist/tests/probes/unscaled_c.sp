* a leading c is no scale factor: ngspice reads 1c as one volt, bare and through a parameter
* observe: obare oparam
* compared against ngspice in unscaled_c.expected (tests/probes/update_expected.sh)
Vbare obare 0 1c
.param cval=1c
Vparam oparam 0 {cval}
.op
