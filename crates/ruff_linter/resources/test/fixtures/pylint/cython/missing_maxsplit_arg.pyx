# PLC0207: missing-maxsplit-arg

# Positive example from docs (should fire)
url = "www.example.com"
prefix = url.split(".")[0]  # PLC0207

# cdef function
cdef void test_in_cdef():
    cdef str url = "www.example.com"
    cdef str prefix = url.split(".")[0]  # PLC0207
    cdef tuple result = url.rsplit(".", 1)  # PLC0207 on rsplit

# cpdef function
cpdef test_in_cpdef():
    s = "a.b.c"
    first = s.split(".")[0]  # PLC0207

# cdef class method
cdef class MyClass:
    def test_in_method(self):
        url = "example.com"
        first = url.split(".")[0]  # PLC0207

# No fire: accessing middle element
def no_fire_middle_element():
    s = "a.b.c"
    middle = s.split(".")[1]  # accessing middle, not first/last

# No fire: no indexing
def c_string_context():
    s = "test"
    result = s.split(".")  # no indexing, should not fire
