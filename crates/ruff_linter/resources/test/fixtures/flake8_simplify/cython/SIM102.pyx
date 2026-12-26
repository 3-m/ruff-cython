# SIM102: collapsible-if
# Test in Python context
a = True
b = True
if a:  # SIM102
    if b:
        c = 1

# Test in cdef function context
cdef void test_cdef():
    cdef bint a_flag = True
    cdef bint b_flag = True
    if a_flag:  # SIM102
        if b_flag:
            pass

# Test in cpdef function context
cpdef void test_cpdef():
    cdef bint a_flag = True
    cdef bint b_flag = True
    if a_flag:  # SIM102
        if b_flag:
            pass

# Test in cdef class
cdef class TestClass:
    def method(self, a, b):
        if a:  # SIM102
            if b:
                pass

# Test with C semantics - C int boolean check
cdef void test_c_bool():
    cdef int x = 1
    if x:  # SIM102
        if True:
            pass

# Negative case
cdef void negative():
    if True:
        x = 1  # statement in between
    if True:
        pass
