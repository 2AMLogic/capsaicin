Decimal literal conversion observed through subtraction
Vref ref 0 3000
Vdot dot 0 3000.1
Vexp exp 0 30001e-1
Vscaled scaled 0 3.0001k
Vneg neg 0 -3000.1
Vnref nref 0 -3000
Edot odot 0 dot ref 1
Eexp oexp 0 exp ref 1
Escaled oscaled 0 scaled ref 1
Eneg oneg 0 nref neg 1
Vwide wide 0 217663274077832.77581e-3
Vwref wref 0 217663274077
Ewide owide 0 wide wref 1
Vmil milcard 0 1mil
Vda dacard 0 1da
.param pmil=1mil
Vpmil milexpr 0 {pmil}
.save v(odot) v(oexp) v(oscaled) v(oneg) v(owide) v(milcard) v(dacard) v(milexpr)
.op
.end
