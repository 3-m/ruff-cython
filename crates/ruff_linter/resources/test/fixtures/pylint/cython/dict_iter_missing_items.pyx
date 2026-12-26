# PLE1141: dict-iter-missing-items

# Python-style usage (should fire)
d = {"a": 1, "b": 2}
for key, value in d:  # PLE1141
    print(key, value)

# Cython: cdef function (should fire)
cdef void cdef_func():
    data = {"x": 10, "y": 20}
    for k, v in data:  # PLE1141
        print(k, v)

# Cython: cpdef function (should fire)
cpdef void cpdef_func():
    data = {"x": 10, "y": 20}
    for k, v in data:  # PLE1141
        print(k, v)

# Cython: cdef class (should fire)
cdef class CythonClass:
    def iterate(self):
        data = {"x": 10, "y": 20}
        for k, v in data:  # PLE1141
            print(k, v)
