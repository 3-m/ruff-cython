# Should trigger - return with value in generator
def gen():
    yield 1
    return 2  # B901

# Cython def version
def cython_gen():
    yield 1
    return 2  # B901

# Ok - no yield
def regular():
    return 2

# Def method in cdef class can have yield
cdef class GenClass:
    def gen_method(self):
        yield 1
        return 2  # B901

# not-applicable(cdef): cython error "'yield' not supported here"
# not-applicable(cpdef): cython error "'yield' not supported here"
