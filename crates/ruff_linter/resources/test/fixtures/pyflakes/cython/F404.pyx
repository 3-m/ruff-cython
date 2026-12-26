# cython-rejects: "from __future__ imports must occur at the beginning of the file"
# not-applicable(cdef): cython error "from __future__ imports must occur at the beginning of the file"
# not-applicable(cpdef): cython error "from __future__ imports must occur at the beginning of the file"
# not-applicable(cdef class): cython error "from __future__ imports must occur at the beginning of the file"

# F404: late-future-import
# Note: Future imports must be at beginning of file
from __future__ import annotations

import os  # This makes the next future import late
from __future__ import division  # F404

# cdef variable at module level
cdef int module_val = 1

# cdef function
cdef void cdef_func():
    pass

# cpdef function
def cpdef_func():
    return None

# cdef class
cdef class MyClass:
    pass

# Negative case - valid code
def proper_code():
    import os
    return os
