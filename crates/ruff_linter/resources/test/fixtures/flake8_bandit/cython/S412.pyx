# suspicious-httpoxy-import in various contexts

# Python baseline
def py_fn():
    from wsgiref.handlers import CGIHandler  # S412

# cdef function
cdef void c_fn():
    from wsgiref.handlers import CGIHandler  # S412

# cpdef function
cpdef void cp_fn():
    from wsgiref.handlers import CGIHandler  # S412

# cdef class with method
cdef class MyClass:
    def method(self):
        from wsgiref.handlers import CGIHandler  # S412

# Negative
def ok_fn():
    import os
