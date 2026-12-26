# SIM110: reimplemented-builtin
from cython.parallel import prange

def check_any(items):
    for x in items:  # SIM110
        if x:
            return True
    return False

# Cython context with cdef
cdef bint cython_check_any(list items):
    cdef object x
    for x in items:  # SIM110
        if x:
            return True
    return False

# Cython context with cpdef
# not-applicable(cpdef): the fix creates a generator expression, and cython rejects it with "closures inside cpdef functions not yet supported"
cpdef bint cython_check_any_cpdef(list items):
    cdef object x
    for x in items:  # no diagnostic: the fix would not compile
        if x:
            return True
    return False

# A function that runs without the GIL can't create a generator expression either.
cdef bint cython_check_any_nogil(int* values, int n) noexcept nogil:
    cdef int i
    for i in range(n):  # no diagnostic: the fix would not compile
        if values[i]:
            return True
    return False

cdef bint cython_check_any_nogil_block(int* values, int n):
    cdef int i
    with nogil:
        for i in range(n):  # no diagnostic: the fix would not compile
            if values[i]:
                return True
        return False

# Functions defined inside a `cdef nogil:` block run without the GIL.
cdef nogil:
    bint cython_check_any_in_nogil_cdef_block(int* values, int n):
        cdef int i
        for i in range(n):  # no diagnostic: the fix would not compile
            if values[i]:
                return True
        return False

# `prange` is only valid as the iterator of a `for` loop, so it can't move into `any(...)`.
cdef bint cython_check_any_prange(int* values, int n):
    cdef int i
    for i in prange(n, nogil=True):  # no diagnostic: the fix would not compile
        if values[i]:
            return True
    return False

# Cython cdef class context
cdef class CheckClass:
    def check_any(self, items):
        for x in items:  # SIM110
            if x:
                return True
        return False
