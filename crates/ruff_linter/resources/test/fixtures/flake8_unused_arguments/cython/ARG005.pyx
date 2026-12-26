# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# Python baseline - Lambda with unused argument (should trigger)
my_lambda1 = lambda x: print("Hello")  # ARG005

# Python baseline - Lambda in def context
def python_func():
    return lambda x: 42  # ARG005

# Python baseline - Lambda with used argument (should not trigger)
my_lambda2 = lambda x: x * 2

# Python negative case - lambda with no arguments
my_lambda3 = lambda: print("No args")

# cdef function with lambda
cdef int cdef_with_lambda():
    f = lambda x: 1  # ARG005
    return f(1)

# cdef class with methods
cdef class TestClass:
    # cdef method with lambda (should report)
    cdef int cdef_method(self):
        g = lambda x: 2  # ARG005
        return g(1)
    
    # def method with lambda (should report)
    def def_method(self):
        h = lambda x: 3  # ARG005
        return h(1)
    
    # def method with used lambda (baseline)
    def def_method_used(self):
        k = lambda x: x * 2
        return k(1)
