DEF BASE = 2
DEF ARRAY_SIZE=BASE*32+1

IF ARRAY_SIZE > 64:  # large configuration
    include "large_arrays.pxi"
    # Keep this branch-specific comment.
ELIF ARRAY_SIZE > 16:  # medium configuration
    include "medium_arrays.pxi"
ELSE:  # small configuration
    include "small_arrays.pxi"

cdef int i, total, bound, step

for i from 0<=i<bound  by  step :  # explicit target
    total += i
else:  # no iterations
    total = -1

for  0 <= i < 10:  # short spelling
    total += i

for i from 10>i>=0 by -1:
    total += i

for i from 0 <= i < (
    first_dimension * second_dimension * third_dimension
):
    total += i

with template[ T,U ]:  # free function template
    void register_pair(T first,U second)

with template[  # template parameters
    V,
    W
]:
    void register_commented(V first, W second)
