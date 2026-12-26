# SIM103: needless-bool
# Test in Python context
def python_func():
    a = True
    if a:  # SIM103
        return True
    else:
        return False

# Test in cdef function context
cdef object cdef_func():
    cdef bint flag = True
    if flag:  # SIM103
        return True
    else:
        return False

# Test in cpdef function context
cpdef object cpdef_func():
    cdef bint flag = True
    if flag:  # SIM103
        return True
    else:
        return False

# Test in cdef class
cdef class TestClass:
    def method(self, a):
        if a:  # SIM103
            return True
        else:
            return False

# Test with C-typed condition (coerced to bool)
cdef object test_c_bool():
    cdef int x = 1
    if x:  # SIM103
        return True
    else:
        return False

# Negative - has other statements
def negative():
    if True:
        print("hello")
        return True
    else:
        return False
