# SIM401: dict-get-with-default
# Python-level dict.get pattern (should fire)
a_dict = {}
if "key" in a_dict:  # SIM401
    value = a_dict["key"]
else:
    value = "default"

# cdef function
cdef void cdef_func():
    cdef dict d = {}
    if "key" in d:  # SIM401
        value = d["key"]
    else:
        value = "default"

# cpdef function
cpdef void cpdef_func():
    d = {}
    if "key" in d:  # SIM401
        value = d["key"]
    else:
        value = "default"

# cdef class with methods
cdef class MyClass:
    def def_method(self):
        a_dict = {}
        if "bar" in a_dict:  # SIM401
            var = a_dict["bar"]
        else:
            var = 0
    
    cdef void cdef_method(self):
        cdef dict d = {}
        if "key" in d:  # SIM401
            value = d["key"]
        else:
            value = "default"
    
    cpdef void cpdef_method(self):
        d = {}
        if "key" in d:  # SIM401
            value = d["key"]
        else:
            value = "default"
