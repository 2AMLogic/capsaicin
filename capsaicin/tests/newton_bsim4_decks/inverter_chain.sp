* three CMOS inverters from a mid-rail input, the gain region of each
* observe: a b c i(vdd)
vdd vdd 0 1.8
vin in 0 0.85
mp1 a in vdd vdd p w=4e-6 l=2e-7
mn1 a in 0 0 n w=2e-6 l=2e-7
mp2 b a vdd vdd p w=4e-6 l=2e-7
mn2 b a 0 0 n w=2e-6 l=2e-7
mp3 c b vdd vdd p w=4e-6 l=2e-7
mn3 c b 0 0 n w=2e-6 l=2e-7
.model n nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 paramchk=0 vth0=0.4 u0=0.04
.model p pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 paramchk=0 vth0=-0.4 u0=0.01
.op
