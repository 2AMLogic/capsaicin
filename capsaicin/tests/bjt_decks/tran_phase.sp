* Forward-current transition on the 349 ps delay scale with a matched control
* SPDX-License-Identifier: MIT
.options reltol=1e-5 abstol=1e-13 vntol=1e-8
.tran 0.004n 6n 0 0.004n
.save i(vc) i(vc0) i(vb)
.model phase npn(is=1e-15 bf=100 tf=1n ptf=20 ikf=1m vaf=50)
.model control npn(is=1e-15 bf=100 tf=1n ptf=0 ikf=1m vaf=50)
vb drive 0 dc 0.65 pulse(0.65 0.7 1n 0.35n 0.35n 2n 8n)
rb drive b 10
vc c 0 dc 1
vc0 c0 0 dc 1
q1 c b 0 phase
q0 c0 b 0 control
.end
