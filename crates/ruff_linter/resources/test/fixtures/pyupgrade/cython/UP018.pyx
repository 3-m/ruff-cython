# UP018: native-literals
# Python baseline
_ = str("foo")  # UP018
_ = str(1)
_ = int(1)  # UP018
_ = bool(True)  # UP018
_ = float(1.0)  # UP018
_ = complex(1j)  # UP018
_ = int()  # UP018
_ = int(1.0)

# cdef function
cdef object cdef_native():
    result = str("bar")  # UP018
    return result

# cpdef function
cpdef object cpdef_native():
    result = str("baz")  # UP018
    return result

# In cdef class
cdef class NativeClass:
    cdef method(self):
        _ = str("test")  # UP018
        return None
    
    cpdef method2(self):
        _ = int(0)  # UP018
        return None
