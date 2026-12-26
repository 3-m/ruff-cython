cdef void cdef_func():
    # fmt: skip
    # ^ RUF028
    pass


cpdef void cpdef_func():
    # fmt: skip
    # ^ RUF028
    pass


cdef class CdefClass:
    def method(self):
        # fmt: skip
        # ^ RUF028
        pass


# Valid case - should not fire
def valid_comments():
    # fmt: off
    x = 1
    # fmt: on
    pass












