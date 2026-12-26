import datetime

# Python case - should fire
datetime.datetime.now()  # DTZ005

# Cython case - cpdef function
cpdef now_cpdef():
    return datetime.datetime.now()  # DTZ005

# Cython case - cdef function
cdef now_cdef():
    return datetime.datetime.now()  # DTZ005

# Cython case - in cdef class
cdef class DateContainer:
    def get_now(self):
        return datetime.datetime.now()  # DTZ005
