# assert-false

# Python: should report
assert False  # B011
assert False, "message"  # B011

# Python: should NOT report
assert True
assert 1 != 2

# cdef function: should report
cdef void c_fn():
    assert False  # B011
    assert False, "message"  # B011

cdef void c_fn_ok():
    assert True  # OK
    assert 1 != 2  # OK


# cpdef function: should report
cpdef void cp_fn():
    assert False  # B011
    assert False, "message"  # B011

cpdef void cp_fn_ok():
    assert True  # OK
    assert 1 != 2  # OK


# cdef class methods: should report
cdef class AssertClass:
    def py_method(self):
        assert False  # B011

    cdef void c_method(self):
        assert False, "message"  # B011

    cpdef void cp_method(self):
        assert False  # B011

    cdef void c_method_ok(self):
        assert True  # OK
