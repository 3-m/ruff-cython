# SIM911: dict-iter-keys-and-values
# Python-level zip(dict.keys(), dict.values()) pattern (should fire)
flag_stars = {"USA": 50, "Slovenia": 3}
for country, stars in zip(flag_stars.keys(), flag_stars.values()):  # SIM911
    pass

# cdef function
cdef void cdef_func():
    cdef dict d = {"a": 1, "b": 2}
    for k, v in zip(d.keys(), d.values()):  # SIM911
        pass

# cpdef function
cpdef void cpdef_func():
    d = {"a": 1, "b": 2}
    for k, v in zip(d.keys(), d.values()):  # SIM911
        pass

# cdef class with methods
cdef class DictProcessor:
    def def_method(self):
        my_dict = {"x": 10, "y": 20}
        for key, val in zip(my_dict.keys(), my_dict.values()):  # SIM911
            pass
    
    cdef void cdef_method(self):
        cdef dict d = {"a": 1, "b": 2}
        for k, v in zip(d.keys(), d.values()):  # SIM911
            pass
    
    cpdef void cpdef_method(self):
        d = {"a": 1, "b": 2}
        for k, v in zip(d.keys(), d.values()):  # SIM911
            pass
