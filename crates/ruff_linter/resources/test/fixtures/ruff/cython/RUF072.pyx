# Should trigger - finally has no effect
def func():
    try:
        return 1
    finally:  # RUF072
        pass

# Cython cdef version
cdef int cfunc():
    try:
        return 1
    finally:  # RUF072
        pass


# Cython cpdef version
cpdef int cpdef_func():
    try:
        return 2
    finally:  # RUF072
        pass


# Cython cdef class version
cdef class MyClass:
    def method(self):
        try:
            return 3
        finally:  # RUF072
            pass


def inline_try():
    if True:
        try: value
        finally: pass  # RUF072


cdef int cdef_inline_try():
    try: return 4
    finally: pass  # RUF072


cpdef int cpdef_inline_try():
    try: first(); second()
    finally: pass  # RUF072
