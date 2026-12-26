# cython-rejects: "future feature nonexistent is not defined"
# not-applicable(cdef): cython error "from __future__ imports must occur at the beginning of the file"
# not-applicable(cpdef): cython error "from __future__ imports must occur at the beginning of the file"
# not-applicable(cdef class): cython error "from __future__ imports must occur at the beginning of the file"

# F407: future-feature-not-defined
# Note: Future imports must be at module level
from __future__ import annotations
from __future__ import nonexistent  # F407

# cdef variable at module level
cdef int module_val = 1

# cdef function
cdef void cdef_func():
    pass

# cpdef function
cpdef object cpdef_func():
    return None

# cdef class
cdef class MyClass:
    pass

# Another invalid future import
from __future__ import invalid_feature  # F407

# Negative case
def check_valid():
    return annotations
