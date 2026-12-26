# UP003: type-of-primitive
# Python baseline
x = 1
_ = type("")  # UP003
_ = type(x)  # No marker: x is a variable, not a literal

# cdef function
cdef object cdef_func():
    result = type("")  # UP003
    return result

# cpdef function
cpdef object cpdef_func():
    result = type(b"")  # UP003
    return result

# cdef class with methods
cdef class MyClass:
    cdef method(self):
        _ = type(0)  # UP003
        return None
    
    cpdef method2(self):
        _ = type(0.0)  # UP003
        return None
    
    def method3(self):
        _ = type(0j)  # UP003
        return None
