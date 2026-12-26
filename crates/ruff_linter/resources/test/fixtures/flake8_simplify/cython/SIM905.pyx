# SIM905: slice-split-with-str
cdef str cdef_func():
    return "a,b".split(",")  # SIM905


cpdef str cpdef_func():
    return "a,b".split(",")  # SIM905


def python_function():
    return "a,b".split(",")  # SIM905


cdef class StringSplitter:
    def def_method(self):
        return "a,b".split(",")  # SIM905
    
    cdef str cdef_method(self):
        return "a,b".split(",")  # SIM905
    
    cpdef str cpdef_method(self):
        return "a,b".split(",")  # SIM905


cdef str non_return_use():
    parts = "a,b".split(",")  # SIM905
    return parts[0]
