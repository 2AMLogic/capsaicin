* expression probes: every value is v(o<id>) at the operating point
* observe: os01 os02 os03 os04 os05 os06 os07 os08 os09 os10 os11 os12 os13 os14 os15 os16 os17 os18 os19 os20 os21 os22 os23 os24 os25 op01 op02 op03 op04 op05 op06 op07 op08 op09 op10 op11 op12 op13 op14 op15 op16 op17 op18 op19 op20 op21 op22 op23 ob01 ob02 ob03 ob04 ob05 ob06 ob07 ob08 ob09 ob10 ob11 ob12 ob13 ob14 ob15 ob16 ob17 ob18 ob19 ob20 ot01 ot02 ot03 ot04 ot05 ot06 ot07 ot08 ot09 ot10 ot11 ot12 ot13 ot14 of01 of02 of03 of04 of05 of06 of07 of08 of09 of10 of11 of12 of13 of14 of15 of16 of17 of18 of19 of20 of21 of22 of23 of24 of25 of26 of27 of28 of29 of30 of31 of32 of33 of34 of35 of36 of37 of38 of39 of40 oq01 oq02 oq03 oq05 oq06 on01 on02 on03 on04 on05 on06 on07 on08 on09 on10 on11 om01 om02 om03 om04 om05 om06
* compared against ngspice in <id>.expected (tests/probes/update_expected.sh)
.param Alpha=2
.param q2=5
.param q1={q2 + 1}
.param q3={q1*2}
.param fwd={back+1}
.param back=7
.param s01 = {1meg}
.param s02 = {100MEG}
.param s03 = {1m}
.param s04 = {1mil}
.param s05 = {10pF}
.param s06 = {1Kohm}
.param s07 = {1G}
.param s08 = {1T}
.param s09 = {1u}
.param s10 = {1n}
.param s11 = {1p}
.param s12 = {1f}
.param s13 = {1a}
.param s14 = {2.5V}
.param s15 = {1e3k}
.param s16 = {1e-3}
.param s17 = {.5}
.param s18 = {1e3}
.param s19 = {100k}
.param s20 = {5.}
.param s21 = {1e+3}
.param s22 = {.5e1}
.param s23 = {1.5e2}
.param s24 = {100k + 1k}
.param s25 = {1e-3*1k}
.param p01 = {-2^2}
.param p02 = {- 3 ^ 2}
.param p03 = {2^3^2}
.param p04 = {2^2^3}
.param p05 = {2^-2^2}
.param p06 = {4^-2}
.param p07 = {(-2)^2}
.param p08 = {-2**2}
.param p09 = {2**3}
.param p10 = {2*-3}
.param p11 = {3 - -2}
.param p12 = {10/4}
.param p13 = {1+2*3^2-1}
.param p14 = {7/2*2}
.param p15 = {5 - 3 - 1}
.param p16 = {2*3%4}
.param p17 = {10%3%2}
.param p18 = {-5%3}
.param p19 = {5%-3}
.param p20 = {2^0.5}
.param p21 = {-(2+3)}
.param p22 = {+3}
.param p23 = {1e30*10}
.param b01 = {1 < 2 == 1}
.param b02 = {2 > 1 != 1}
.param b03 = {1 < 2 < 3}
.param b04 = {(2<3) && (4>3)}
.param b05 = {0 || 0}
.param b06 = {1 || 0 && 0}
.param b07 = {(1 || 0) && 0}
.param b08 = {!0}
.param b09 = {!5}
.param b10 = {2 <= 2}
.param b11 = {2 >= 3}
.param b12 = {3 == 3.0}
.param b13 = {3 != 3}
.param b14 = {2 != 3}
.param b15 = {2 == 3}
.param b16 = {0 || 3}
.param b17 = {1 && 2}
.param b18 = {0.5 && 1}
.param b19 = {1 < 2 == 3 > 2}
.param b20 = {2 < 1 != 0}
.param t01 = {0.3 ? 10 : 20}
.param t02 = {0 ? 10 : 20}
.param t03 = {0.0 ? 10 : 20}
.param t04 = {-1 ? 10 : 20}
.param t05 = {0.5 ? 10 : 20}
.param t06 = {0.49 ? 10 : 20}
.param t07 = {0.7 ? 10 : 20}
.param t08 = {0 ? 2 : 3 ? 4 : 5}
.param t09 = {1 ? 2 : 3 ? 4 : 5}
.param t10 = {0 ? 1 : 0 ? 2 : 3}
.param t11 = {1 ? (0 ? 1 : 2) : 3}
.param t12 = {(1 ? 2 : 3) + 4}
.param t13 = {1 ? 10 : 1/0}
.param t14 = {0 ? 1/0 : 10}
.param f01 = {log(10)}
.param f02 = {ln(2.718281828459045)}
.param f03 = {log10(100)}
.param f04 = {int(-2.7)}
.param f05 = {int(-0.5)}
.param f06 = {int(2.7)}
.param f07 = {floor(-2.5)}
.param f08 = {floor(-0.5)}
.param f09 = {ceil(-2.5)}
.param f10 = {ceil(-0.5)}
.param f11 = {min(3, -2)}
.param f12 = {max(3,-2)}
.param f13 = {pwr(-2, 3)}
.param f14 = {pwr(-2, 0.5)}
.param f15 = {pow(2,10)}
.param f16 = {pow(2,0.5)}
.param f17 = {sgn(-3)}
.param f18 = {sgn(0)}
.param f19 = {sqr(-3)}
.param f20 = {sqrt(16)}
.param f21 = {exp(0)}
.param f22 = {exp(1)}
.param f23 = {abs(-2.5)}
.param f24 = {abs(-1e-30)}
.param f25 = {cos(0)}
.param f26 = {sin(1)}
.param f27 = {tan(0.5)}
.param f28 = {sinh(0.5)}
.param f29 = {cosh(0.5)}
.param f30 = {tanh(0.5)}
.param f31 = {asin(1)}
.param f32 = {acos(0.5)}
.param f33 = {atan(1)}
.param f34 = {asinh(1)}
.param f35 = {acosh(2)}
.param f36 = {atanh(0.5)}
.param f37 = {sqrt(2)*sqrt(2)}
.param f38 = {max(min(5, 3), 2)}
.param f39 = {exp(ln(7))}
.param f40 = {abs(2-3)*10}
.param q01 = {alpha*ALPHA}
.param q02 = {q1}
.param q03 = {q2 + 1}
.param q05 = {q3*2}
.param q06 = {fwd}
* a '-' after an operator negates the next number, not the operand after it
.param n01 = {2^-3+1}
.param n02 = {2^-(3)+1}
.param n03 = {2^(-(3))+1}
.param n04 = {2**-(3)+1}
.param n05 = {2^-(3)-1}
.param n06 = {2^-(3)*2}
.param n07 = {2^-(3)^2}
.param n08 = {2^-3^2}
.param n09 = {1+-(3)+1}
.param n10 = {0 ? 2^-(3) : 3}
.param n11 = {2^-abs(-3)+1}
* ^ and ** raise the magnitude of their base
.param m01 = {(-4)^0.5}
.param m02 = {(-4)**0.5}
.param m03 = {(-4)^3}
.param m04 = {(-4)^-1}
.param m05 = {-4^0.5}
.param m06 = {(2-6)^0.5}
vs01 os01 0 {s01}
vs02 os02 0 {s02}
vs03 os03 0 {s03}
vs04 os04 0 {s04}
vs05 os05 0 {s05}
vs06 os06 0 {s06}
vs07 os07 0 {s07}
vs08 os08 0 {s08}
vs09 os09 0 {s09}
vs10 os10 0 {s10}
vs11 os11 0 {s11}
vs12 os12 0 {s12}
vs13 os13 0 {s13}
vs14 os14 0 {s14}
vs15 os15 0 {s15}
vs16 os16 0 {s16}
vs17 os17 0 {s17}
vs18 os18 0 {s18}
vs19 os19 0 {s19}
vs20 os20 0 {s20}
vs21 os21 0 {s21}
vs22 os22 0 {s22}
vs23 os23 0 {s23}
vs24 os24 0 {s24}
vs25 os25 0 {s25}
vp01 op01 0 {p01}
vp02 op02 0 {p02}
vp03 op03 0 {p03}
vp04 op04 0 {p04}
vp05 op05 0 {p05}
vp06 op06 0 {p06}
vp07 op07 0 {p07}
vp08 op08 0 {p08}
vp09 op09 0 {p09}
vp10 op10 0 {p10}
vp11 op11 0 {p11}
vp12 op12 0 {p12}
vp13 op13 0 {p13}
vp14 op14 0 {p14}
vp15 op15 0 {p15}
vp16 op16 0 {p16}
vp17 op17 0 {p17}
vp18 op18 0 {p18}
vp19 op19 0 {p19}
vp20 op20 0 {p20}
vp21 op21 0 {p21}
vp22 op22 0 {p22}
vp23 op23 0 {p23}
vb01 ob01 0 {b01}
vb02 ob02 0 {b02}
vb03 ob03 0 {b03}
vb04 ob04 0 {b04}
vb05 ob05 0 {b05}
vb06 ob06 0 {b06}
vb07 ob07 0 {b07}
vb08 ob08 0 {b08}
vb09 ob09 0 {b09}
vb10 ob10 0 {b10}
vb11 ob11 0 {b11}
vb12 ob12 0 {b12}
vb13 ob13 0 {b13}
vb14 ob14 0 {b14}
vb15 ob15 0 {b15}
vb16 ob16 0 {b16}
vb17 ob17 0 {b17}
vb18 ob18 0 {b18}
vb19 ob19 0 {b19}
vb20 ob20 0 {b20}
vt01 ot01 0 {t01}
vt02 ot02 0 {t02}
vt03 ot03 0 {t03}
vt04 ot04 0 {t04}
vt05 ot05 0 {t05}
vt06 ot06 0 {t06}
vt07 ot07 0 {t07}
vt08 ot08 0 {t08}
vt09 ot09 0 {t09}
vt10 ot10 0 {t10}
vt11 ot11 0 {t11}
vt12 ot12 0 {t12}
vt13 ot13 0 {t13}
vt14 ot14 0 {t14}
vf01 of01 0 {f01}
vf02 of02 0 {f02}
vf03 of03 0 {f03}
vf04 of04 0 {f04}
vf05 of05 0 {f05}
vf06 of06 0 {f06}
vf07 of07 0 {f07}
vf08 of08 0 {f08}
vf09 of09 0 {f09}
vf10 of10 0 {f10}
vf11 of11 0 {f11}
vf12 of12 0 {f12}
vf13 of13 0 {f13}
vf14 of14 0 {f14}
vf15 of15 0 {f15}
vf16 of16 0 {f16}
vf17 of17 0 {f17}
vf18 of18 0 {f18}
vf19 of19 0 {f19}
vf20 of20 0 {f20}
vf21 of21 0 {f21}
vf22 of22 0 {f22}
vf23 of23 0 {f23}
vf24 of24 0 {f24}
vf25 of25 0 {f25}
vf26 of26 0 {f26}
vf27 of27 0 {f27}
vf28 of28 0 {f28}
vf29 of29 0 {f29}
vf30 of30 0 {f30}
vf31 of31 0 {f31}
vf32 of32 0 {f32}
vf33 of33 0 {f33}
vf34 of34 0 {f34}
vf35 of35 0 {f35}
vf36 of36 0 {f36}
vf37 of37 0 {f37}
vf38 of38 0 {f38}
vf39 of39 0 {f39}
vf40 of40 0 {f40}
vq01 oq01 0 {q01}
vq02 oq02 0 {q02}
vq03 oq03 0 {q03}
vq05 oq05 0 {q05}
vq06 oq06 0 {q06}
vn01 on01 0 {n01}
vn02 on02 0 {n02}
vn03 on03 0 {n03}
vn04 on04 0 {n04}
vn05 on05 0 {n05}
vn06 on06 0 {n06}
vn07 on07 0 {n07}
vn08 on08 0 {n08}
vn09 on09 0 {n09}
vn10 on10 0 {n10}
vn11 on11 0 {n11}
vm01 om01 0 {m01}
vm02 om02 0 {m02}
vm03 om03 0 {m03}
vm04 om04 0 {m04}
vm05 om05 0 {m05}
vm06 om06 0 {m06}
.op
