# SIM910: dict-get-with-none-default
d = {}
x = d.get("key", None)  # SIM910

# cdef function
cdef void cdef_func():
    cdef dict d = {}
    cdef object val = d.get("key", None)  # SIM910

# cpdef function
cpdef void cpdef_func():
    d = {}
    val = d.get("key", None)  # SIM910

# cdef class with methods
cdef class DictGetter:
    def def_method(self):
        d = {}
        x = d.get("key", None)  # SIM910
    
    cdef void cdef_method(self):
        cdef dict d = {}
        cdef object val = d.get("key", None)  # SIM910
    
    cpdef void cpdef_method(self):
        d = {}
        val = d.get("key", None)  # SIM910

# OK: with explicit default
def ok_get():
    d = {}
    return d.get("key", "default")

# OK: without default
def ok_get_no_default():
    d = {}
    return d.get("key")
