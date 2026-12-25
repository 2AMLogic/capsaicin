* Saved vectors: every form the parser reads, over two cards
V1 in 0 1
R1 in out 1k
R2 out 0 1k
.save all
.save v(out) i(v1) v(v1#branch) v(x1.m)
+ v(nothere)
.tran 1u 2u
.end
