# RUF001: ambiguous-unicode-character-string

# Should fire: contains ambiguous Unicode character (Greek eta instead of H)
print("Ηello, world!")  # RUF001

# Valid: regular ASCII
print("Hello, world!")

# Should fire: ambiguous Unicode in variable name (would fire with RUF002, but test here)
greeting = "Ηi"  # RUF001

# Cython case: same logic applies
def cython_print():
    # Should fire: ambiguous Unicode in string
    print("Ηello from Cython")  # RUF001

cdef void cython_cdef_print():
    # Should fire: ambiguous Unicode in cdef function
    cdef str msg = "Ηello cdef"  # RUF001

cpdef str cpdef_print(str prefix):
    # Should fire: ambiguous Unicode in cpdef function
    return prefix + "Ηello cpdef"  # RUF001

cdef class StringChecker:
    def check(self):
        # Should fire: ambiguous Unicode in cdef class method
        return "Ηello from class"  # RUF001

# Multi-line string equivalent (using string concatenation)
multi = "This string contains Η character (should fire)"  # RUF001

# Cython: multi-line equivalent
def cython_multiline():
    msg = "Ηello from Cython"  # RUF001
    print(msg)
