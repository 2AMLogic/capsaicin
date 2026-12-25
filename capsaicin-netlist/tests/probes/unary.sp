* expression probe: sgn of a not-a-number and a run of minus signs after the caret, where two evaluators disagreed; every value is v(o<id>) at the operating point
* observe: osgn_nan osgn_sqrt osgn_zero ominus1 ominus2 ominus3 ominus_bang
* compared against ngspice in unary.expected (tests/probes/update_expected.sh)
.param sgn_nan = {sgn(0/0)}
.param sgn_sqrt = {sgn(sqrt(-1))}
.param sgn_zero = {sgn(0)}
.param minus1 = {2^-1}
.param minus2 = {2^- -1}
.param minus3 = {2^- - -1}
.param minus_bang = {2^!0}
vsgn_nan osgn_nan 0 {sgn_nan}
vsgn_sqrt osgn_sqrt 0 {sgn_sqrt}
vsgn_zero osgn_zero 0 {sgn_zero}
vminus1 ominus1 0 {minus1}
vminus2 ominus2 0 {minus2}
vminus3 ominus3 0 {minus3}
vminus_bang ominus_bang 0 {minus_bang}
.op
