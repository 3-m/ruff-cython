import pytest


# RUF005: Collection literal concatenation
# Python baseline
def python_ruf005():
    items = [1, 2]
    combined = [0] + items  # RUF005

# cdef function
cdef list cdef_ruf005():
    items = [1, 2]
    combined = [0] + items  # RUF005
    return combined

# cpdef function
cpdef list cpdef_ruf005():
    items = [1, 2]
    combined = [0] + items  # RUF005
    return combined

# cdef class method
cdef class RUF005Class:
    def method(self):
        items = [1, 2]
        combined = [0] + items  # RUF005
        return combined


# RUF015: Unnecessary iterable allocation for first element
# Python baseline
def python_ruf015():
    x = range(10)
    first = list(x)[0]  # RUF015

# cdef function
cdef object cdef_ruf015():
    x = range(10)
    first = list(x)[0]  # RUF015
    return first

def counted_ruf015(n):
    return [value for value from 0 <= value < n][0]  # no diagnostic

# cpdef function
cpdef object cpdef_ruf015():
    x = range(10)
    first = list(x)[0]  # RUF015
    first_from_comprehension = [value * 2 for value in x][0]  # no diagnostic
    return first

# cdef class method
cdef class RUF015Class:
    def method(self):
        x = range(10)
        first = list(x)[0]  # RUF015
        return first


# RUF021: Parenthesize chained operators
# Python baseline
def python_ruf021():
    value = True or False and True  # RUF021

# cdef function
cdef bint cdef_ruf021():
    value = True or False and True  # RUF021
    return value

# cpdef function
cpdef bint cpdef_ruf021():
    value = True or False and True  # RUF021
    return value

# cdef class method
cdef class RUF021Class:
    def method(self):
        value = True or False and True  # RUF021
        return value


# RUF043: Pytest raises ambiguous pattern
# Python baseline
def python_raises():
    with pytest.raises(ValueError, match="invalid."):  # RUF043
        pass

# cdef function
cdef void cdef_raises():
    with pytest.raises(ValueError, match="invalid."):  # RUF043
        pass

# cpdef function
cpdef void cpdef_raises():
    with pytest.raises(ValueError, match="invalid."):  # RUF043
        pass

# cdef class method
cdef class RUF043Class:
    def method(self):
        with pytest.raises(ValueError, match="invalid."):  # RUF043
            pass


# RUF059: Unused unpacked variable
# Python baseline  
def python_ruf059():
    pair = (1, 2)
    first, second = pair  # RUF059

# cdef function
cdef void cdef_ruf059():
    pair = (1, 2)
    first, second = pair  # RUF059
    return

# cpdef function
cpdef void cpdef_ruf059():
    pair = (1, 2)
    first, second = pair  # RUF059
    return

# cdef class method
cdef class RUF059Class:
    def method(self):
        pair = (1, 2)
        first, second = pair  # RUF059
        return


# Negative case
def negative():
    x = 1
    y = 2
    return x + y
