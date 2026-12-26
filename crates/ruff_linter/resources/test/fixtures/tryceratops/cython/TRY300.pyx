# TRY300: try-consider-else

def process():
    return 42


# Python baseline: bad
def bad():
    try:
        a = 1
        b = process()
        return b  # TRY300
    except Exception:
        pass


# Python baseline: good (uses else)
def good():
    try:
        a = 1
        b = process()
    except Exception:
        pass
    else:
        return b


# Python baseline: negative (no return)
def negative():
    try:
        a = 1
        b = process()
    except Exception:
        pass


# cdef function: bad (return inside try)
cdef cdef_bad():
    try:
        a = 1
        b = process()
        return b  # TRY300
    except Exception:
        pass


# cpdef function: bad (return inside try)
cpdef cpdef_bad():
    try:
        a = 1
        b = process()
        return b  # TRY300
    except Exception:
        pass


# cdef class with methods
cdef class MyClass:
    def method_def(self):
        try:
            a = 1
            b = process()
            return b  # TRY300
        except Exception:
            pass

    cdef cdef_method(self):
        try:
            a = 1
            b = process()
            return b  # TRY300
        except Exception:
            pass

    cpdef cpdef_method(self):
        try:
            a = 1
            b = process()
            return b  # TRY300
        except Exception:
            pass
