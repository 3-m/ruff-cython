# RUF070: unnecessary-assign-before-yield
# not-applicable(cdef): cython error "'yield' not supported here"
# not-applicable(cpdef): cython error "'yield' not supported here"

def foo():
    x = 1
    yield x  # RUF070

def foo():
    x = [1, 2, 3]
    yield from x  # RUF070

def foo():
    for i in range(10):
        x = i * 2
        yield x  # RUF070

# Negative case: variable used elsewhere
def bar():
    x = 1
    print(x)
    yield x  # No violation - x is used

# Cython: def method in cdef class (can yield)
cdef class YieldClass:
    def gen_method(self):
        """def method in cdef class can yield"""
        x = 1
        yield x  # RUF070
    
    def gen_from_method(self):
        x = [1, 2, 3]
        yield from x  # RUF070
    
    def gen_used(self):
        """Variable used elsewhere - no violation"""
        x = 5
        print(x)
        yield x
