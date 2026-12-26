# UP033: lru_cache_with_maxsize_none
# @functools.lru_cache(maxsize=None) should use @functools.cache

import functools

# Python baseline: should fire
@functools.lru_cache(maxsize=None)  # UP033
def py_func():
    return 42

# Python baseline: should NOT fire
@functools.lru_cache(maxsize=128)
def py_func2():
    return 99

# Regular Python function inside module: should fire
def regular_func_in_module():
    @functools.lru_cache(maxsize=None)  # UP033
    def inner():
        return 100
    return inner

# not-applicable(cdef): cython error "Cdef functions cannot take arbitrary decorators."
# not-applicable(cpdef): cython error "Cdef functions cannot take arbitrary decorators."

# cdef class with method: should fire (only def methods support decorators)
cdef class MyClass:
    # def method: should fire
    @functools.lru_cache(maxsize=None)  # UP033
    def method_def(self):
        return 1

# Negative case: correct cache usage
@functools.lru_cache(maxsize=256)
def negative_case():
    return 10
