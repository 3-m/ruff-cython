# Unnecessary lambda
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

x = lambda y: y + 1

# Use function reference instead
def add_one(y):
    return y + 1

# In cdef function
cdef int add_one_cdef(int y):
    return y + 1

cdef void test_cdef():
    z = lambda w: add_one_cdef(w)  # PLW0108

# In cdef class - lambda that calls a function (should fire)
def add_one(y):
    return y + 1

cdef class Adder:
    cdef object func
    
    def __init__(self):
        self.func = lambda y: add_one(y)  # PLW0108

# Another case - lambda in attribute that's not a function call
cdef class NonApplicable:
    cdef object compute
    
    def setup(self):
        # This is not a function call, so it doesn't trigger the rule
        self.compute = lambda y: y + 1

# Should fire: unnecessary lambda in return/standalone
y = lambda w: add_one(w)  # PLW0108
