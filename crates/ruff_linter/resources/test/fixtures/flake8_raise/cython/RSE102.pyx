# RSE102: unnecessary-paren-on-raise-exception

# Python baseline: OK - raise without parentheses
def ok_raise():
    raise ValueError

# Python baseline: OK - raise with arguments
def ok_with_args():
    raise ValueError("error message")

# Python baseline: Error - raise with empty parentheses
def error_empty_paren():
    raise ValueError()  # RSE102

# Python baseline: Error - with whitespace
def error_with_space():
    raise TypeError ()  # RSE102

# Python baseline: Error - with newline
def error_with_newline():
    raise RuntimeError(  # RSE102
    )

# Cython: cdef function with unnecessary parens
cdef void cdef_raise():
    raise ValueError()  # RSE102

# Cython: cdef class method with unnecessary parens
cdef class CythonClass:
    def method(self):
        raise TypeError()  # RSE102
        raise ValueError("msg")  # OK

# Cython: cpdef function with unnecessary parens
cpdef cpdef_raise():
    raise RuntimeError()  # RSE102
