* expression probe: parameter name aliases; every value is v(o<id>) at the operating point
* observe: osingle_braced osingle_bare omicro_braced omicro_bare oaccent_braced oaccent_bare owidth_two owidth_three ospace_bare ospace_braced
.param single_µ = 3
.param single_braced = {single_U*2}
.param single_bare = single_u
.param gain_µ = 5
.param micro_braced = {gain_µ*2}
.param micro_bare = gain_µ
.param gain_u = 7
.param gain_É = 5
.param gain_ä = 7
.param accent_braced = {gain_é*2}
.param accent_bare = gain___
.param widthK = 11
.param width__ = 13
.param width_two = {width__}
.param width_three = width___
* A non-breaking space (U+00A0) follows "space" in the declaration and references.
.param space  = 17
.param space_bare = space 
.param space_braced = {space *2}
vsingle_braced osingle_braced 0 {single_braced}
vsingle_bare osingle_bare 0 {single_bare}
vmicro_braced omicro_braced 0 {micro_braced}
vmicro_bare omicro_bare 0 {micro_bare}
vaccent_braced oaccent_braced 0 {accent_braced}
vaccent_bare oaccent_bare 0 {accent_bare}
vwidth_two owidth_two 0 {width_two}
vwidth_three owidth_three 0 {width_three}
vspace_bare ospace_bare 0 {space_bare}
vspace_braced ospace_braced 0 {space_braced}
.op
