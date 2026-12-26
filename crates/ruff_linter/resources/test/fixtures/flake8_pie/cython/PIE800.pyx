# Python baseline: unnecessary spread in dict
foo = {"A": 1, "B": 2}
bar = {**foo, **{"C": 3}}  # PIE800

# cdef function: C-typed data with dict spread
cdef dict c_foo_1 = {"X": 10}
cdef dict c_bar_1 = {**c_foo_1, **{"Y": 20}}  # PIE800

# cdef function: inside cdef function
cdef dict get_merged_dict():
    cdef dict a = {"p": 1}
    cdef dict b = {**a, **{"q": 2}}  # PIE800
    return b

# Negative: valid spread pattern with variable (should not fire)
c_valid = {**c_foo_1, "b": 2}

# cpdef function - dict spread also fires here
cpdef dict cp_fn():
    return {**{"x": 1}, "y": 2}  # PIE800

# cdef class - dict spread in method
cdef class CythonClass:
    def get_dict(self):
        return {**{"key": "val"}, "other": 1}  # PIE800



