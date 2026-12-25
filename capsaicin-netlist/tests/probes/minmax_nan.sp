* expression probe: NaN argument order in min and max; every value is v(o<id>) at the operating point
* observe: omin_nan_first omin_nan_second omax_nan_first omax_nan_second
* compared against ngspice in minmax_nan.expected (tests/probes/update_expected.sh)
.param min_nan_first = {sgn(min(0*1e400,5))}
.param min_nan_second = {min(5,0*1e400)}
.param max_nan_first = {sgn(max(0*1e400,5))}
.param max_nan_second = {max(5,0*1e400)}
vmin_nan_first omin_nan_first 0 {min_nan_first}
vmin_nan_second omin_nan_second 0 {min_nan_second}
vmax_nan_first omax_nan_first 0 {max_nan_first}
vmax_nan_second omax_nan_second 0 {max_nan_second}
.op
