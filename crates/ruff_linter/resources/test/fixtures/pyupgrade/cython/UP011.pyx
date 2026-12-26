# UP011: lru-cache-without-parameters
import functools

# Python baseline
@functools.lru_cache()  # UP011
def f():
    pass

@functools.lru_cache(maxsize=10)
def g():
    pass

# Cython context: cdef and cpdef functions cannot take decorators
# not-applicable(cdef): cython error "Cdef functions cannot take arbitrary decorators"
# not-applicable(cpdef): cython error "Cdef functions cannot take arbitrary decorators"

# cdef function (no decorator)
cdef int cdef_cached():
    return 42

# cpdef function (no decorator)
cpdef int cpdef_cached():
    return 43

# In cdef class with def method
cdef class CacheClass:
    @functools.lru_cache()  # UP011
    def method(self):
        return 44
