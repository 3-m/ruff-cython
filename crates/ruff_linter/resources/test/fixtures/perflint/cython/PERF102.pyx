# PERF102 - incorrect-dict-iterator

# Python baseline: bad
def f():
    some_dict = {"a": 1, "b": 2}
    for _, value in some_dict.items():  # PERF102
        print(value)

# Python baseline: good
def f_good():
    some_dict = {"a": 1, "b": 2}
    for key, value in some_dict.items():  # silent
        print(key, value)

# cdef
cdef void cdef_dict_iter():
    some_dict = {"a": 1, "b": 2}
    for _, value in some_dict.items():  # PERF102
        print(value)

# cpdef
cpdef void cpdef_dict_iter():
    some_dict = {"a": 1, "b": 2}
    for _, value in some_dict.items():  # PERF102
        print(value)

# cdef class
cdef class DictIterator:
    def py_method(self):
        some_dict = {"a": 1, "b": 2}
        for _, value in some_dict.items():  # PERF102
            print(value)
    
    cdef void c_method(self):
        some_dict = {"a": 1, "b": 2}
        for _, value in some_dict.items():  # PERF102
            print(value)
