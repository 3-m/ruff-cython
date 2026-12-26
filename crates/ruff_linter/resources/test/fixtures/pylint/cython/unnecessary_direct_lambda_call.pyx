# PLC3002: unnecessary-direct-lambda-call

# Positive example from docs (should fire)
area = (lambda r: 3.14 * r**2)(5)  # PLC3002

# cdef function
cdef void cdef_func():
    cdef int result = (lambda x: x + 1)(10)  # PLC3002

# cpdef function
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# cdef class method
cdef class MyClass:
    def test_in_method(self):
        output = (lambda s: s.upper())("hello")  # PLC3002

# No fire: storing lambda
def no_fire_store_lambda():
    f = lambda x: x + 1
    result = f(10)

# No fire: passing lambda to function
def no_fire_pass_lambda():
    result = list(map(lambda x: x * 2, [1, 2, 3]))
