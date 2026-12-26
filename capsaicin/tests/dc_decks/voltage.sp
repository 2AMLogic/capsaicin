* The last step falls short of the stop
* SPDX-License-Identifier: MIT
.param top=1 step={top*0.3}
Vbias in 0 7
R1 in out 1k
R2 out 0 3k
.dc Vbias 0 {top} {step}
.save v(out) v(vbias#branch)
.save v(out) v(missing)
.end
