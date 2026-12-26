# RUF010: explicit-f-string-type-conversion

# Python context: should trigger
bla = b"bla"
f"{str(bla)}"  # RUF010
f"{repr(bla)}"  # RUF010
f"{ascii(bla)}"  # RUF010

# Python def function with Python strings
def python_strings():
    data = b"data"
    # Should trigger
    result = f"{str(data)}"  # RUF010
    return result

# cdef function with f-string conversion
cdef object cdef_strings():
    data = b"data"
    # Should trigger
    result = f"{str(data)}"  # RUF010
    return result

# cpdef function with f-string conversion
cpdef object cpdef_strings():
    data = b"data"
    # Should trigger
    result = f"{str(data)}"  # RUF010
    return result

# cdef class method with f-string conversion
cdef class MyClass:
    def method(self):
        data = b"data"
        # Should trigger
        result = f"{str(data)}"  # RUF010
        return result

# No diagnostic: already using format specifiers
f"{bla!s}"  # OK
f"{bla!r}"  # OK
f"{bla!a}"  # OK

# No diagnostic: str() with encoding argument
data = b"hello"
f"{str(data, 'utf-8')}"  # OK
