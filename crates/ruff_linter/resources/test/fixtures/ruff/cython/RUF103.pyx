# RUF103: invalid-suppression-comment
# Checks for invalid suppression comments like missing codes

# Python case
# ruff: disable
# ^ RUF103

def foo():
    pass

# Cython case
cdef int bar():
    # ruff: disable
    # ^ RUF103
    return 0

# Valid suppression
# ruff: disable[E501]
def valid_suppression():
    pass


# Cpdef case with invalid suppression
cpdef int baz():
    # ruff: disable
    # ^ RUF103
    return 1


# Cdef class with invalid suppression
cdef class MyClass:
    def method(self):
        # ruff: disable
        # ^ RUF103
        return 2
