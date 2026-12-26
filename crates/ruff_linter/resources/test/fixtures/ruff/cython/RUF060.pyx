if 1 not in set():  # RUF060
    pass
if "x" in []:  # RUF060
    pass

# cdef function
cdef void cdef_empty():
    if 1 not in tuple():  # RUF060
        pass

# cpdef function
cpdef void cpdef_empty():
    if 1 not in set():  # RUF060
        pass

# cdef class
cdef class EmptyClass:
    def method(self):
        if "x" in []:  # RUF060
            pass
