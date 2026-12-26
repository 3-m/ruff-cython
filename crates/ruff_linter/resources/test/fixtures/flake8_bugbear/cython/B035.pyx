# B035: static key dict comprehension
# Python case
data = ["some", "Data"]
{"key": value.upper() for value in data}  # B035

# Cython cdef function
cdef void test_b035():
    cdef list data = ["some", "Data"]
    # Should fire: static key
    {"key": value.upper() for value in data}  # B035
    
    # Should not fire: key varies
    {value: value.upper() for value in data}

# Cython cpdef function
cpdef void cpdef_test_b035():
    {"key": x for x in [1, 2, 3]}  # B035

# Cython cdef class
cdef class MyClass:
    def test(self):
        # Should fire
        data = [1, 2, 3]
        {"static": x for x in data}  # B035
