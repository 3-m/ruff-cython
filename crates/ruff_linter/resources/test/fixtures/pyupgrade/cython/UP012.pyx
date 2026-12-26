# UP012: unnecessary-encode-utf8
# Python baseline
_ = "foo".encode("utf-8")  # UP012
_ = "foo".encode("latin-1")

# cdef function
cdef object cdef_encode():
    return "bar".encode("utf-8")  # UP012

# cpdef function
cpdef object cpdef_encode():
    return "baz".encode("utf-8")  # UP012

# In cdef class
cdef class EncodeClass:
    cdef method(self):
        _ = "test".encode("utf-8")  # UP012
        return None
    
    cpdef method2(self):
        return "method2".encode("utf-8")  # UP012
