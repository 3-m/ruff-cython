# TRY003: raise-vanilla-args

class CustomException(Exception):
    pass

# Python baseline: bad
def bad_raise():
    a = 1
    if a == 1:
        raise CustomException("Long message")  # TRY003


# Python baseline: good (short message)
def good_short():
    a = 1
    if a == 1:
        raise CustomException("short")  # silent


# Python baseline: negative (no message)
def negative():
    a = 1
    if a == 1:
        raise CustomException()  # silent


# cdef function: raise with long message
cdef cdef_raise():
    a = 1
    if a == 1:
        raise CustomException("Long message")  # TRY003


# cpdef function: raise with long message
cpdef cpdef_raise():
    a = 1
    if a == 1:
        raise CustomException("Long message")  # TRY003


# cdef class with methods
cdef class MyClass:
    def method_def(self):
        a = 1
        if a == 1:
            raise CustomException("Long message")  # TRY003

    cdef cdef_method(self):
        a = 1
        if a == 1:
            raise CustomException("Long message")  # TRY003

    cpdef cpdef_method(self):
        a = 1
        if a == 1:
            raise CustomException("Long message")  # TRY003
