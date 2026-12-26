# suspicious-xmlrpc-import in various contexts

# Python baseline
def py_fn():
    import xmlrpc  # S411

# cdef function
cdef void c_fn():
    import xmlrpc  # S411

# cpdef function
cpdef void cp_fn():
    import xmlrpc  # S411

# cdef class with method
cdef class MyClass:
    def method(self):
        import xmlrpc  # S411

# Negative
def ok_fn():
    import os
