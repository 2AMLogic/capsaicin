* The drain admittance of a reverse-biased junction, with and without
* the five substrate resistors. The gate, source and bulk are grounded.
* SPDX-License-Identifier: MIT
vd d 0 0.5 ac 1
vbare bare 0 0.5 ac 1
m1 d 0 0 0 network w=2e-6 l=2e-7 ad=1e-10
m2 bare 0 0 0 plain w=2e-6 l=2e-7 ad=1e-10
.model network nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 paramchk=0 vth0=0.4 u0=0.04 cjd=1e-3 rbodymod=1 rbpb=1e4 rbps=1e4 rbpd=1e4 rbsb=1e4 rbdb=1e4
.model plain nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 paramchk=0 vth0=0.4 u0=0.04 cjd=1e-3 rbodymod=0
.ac dec 1 1meg 1g
.save i(vd) i(vbare)
.end
