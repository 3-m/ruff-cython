# distutils: language = c++
# A `with template` block holds exactly one C declaration written without `cdef`.
with template[T]:
    int identity(int value):
        return value
