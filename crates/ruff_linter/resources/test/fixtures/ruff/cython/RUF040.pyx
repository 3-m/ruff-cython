assert True, 1  # RUF040
assert True, 3.14  # RUF040
assert True, True  # RUF040

assert True, "message"

x = 1

# Python line 10
assert True, 1  # RUF040

# cdef function
cdef void cdef_check():
    assert True, 1  # RUF040
    pass

# cpdef function
cpdef void cpdef_check():
    assert True, 1  # RUF040
    pass

# cdef class
cdef class AssertClass:
    def check(self):
        assert True, 1  # RUF040
        pass
