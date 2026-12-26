# Python case: duplicate exceptions in try/except
try:
    a = 1
except ValueError:
    a = 2
except ValueError:  # B025
    a = 2

# Cython case: duplicate exceptions in cpdef function
cpdef void cython_test_duplicates():
    try:
        a = 1
    except ValueError:
        a = 2
    except ValueError:  # B025
        a = 2

# Cython case: duplicate exceptions in cdef function
cdef void cdef_test_duplicates():
    try:
        a = 1
    except ValueError:
        a = 2
    except ValueError:  # B025
        a = 2

# Cython cdef class case
cdef class DuplicateExceptionChecker:
    def check_duplicates(self):
        try:
            a = 1
        except ValueError:
            a = 2
        except ValueError:  # B025
            a = 2

# OK case: different exceptions
try:
    a = 1
except ValueError:
    a = 2
except TypeError:
    a = 2
