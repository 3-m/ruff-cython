# PERF403 - manual-dict-comprehension

# Python baseline: bad
def f():
    fruit = ["apple", "pear", "orange"]
    result = {}
    for idx, name in enumerate(fruit):
        result[idx] = name  # PERF403

# Python baseline: good
def f_good():
    fruit = ["apple", "pear", "orange"]
    result = {idx: name for idx, name in enumerate(fruit)}  # silent

# cdef
cdef void cdef_manual_dict():
    fruit = ["apple", "pear"]
    result = {}
    cdef int idx
    for idx, name in enumerate(fruit):
        result[idx] = name  # PERF403

# cpdef
cpdef void cpdef_manual_dict():
    fruit = ["apple", "pear"]
    result = {}
    cdef int idx
    for idx, name in enumerate(fruit):
        result[idx] = name  # PERF403

# cdef class
cdef class DictBuilder:
    def py_method(self):
        fruit = ["apple", "pear"]
        result = {}
        for idx, name in enumerate(fruit):
            result[idx] = name  # PERF403
    
    cdef void c_method(self):
        fruit = ["apple", "pear"]
        result = {}
        cdef int idx
        for idx, name in enumerate(fruit):
            result[idx] = name  # PERF403
