# Type qualifiers print as `const volatile`.
cdef volatile const int x
cdef const volatile int y

# Sign and width keywords print sign first.
cdef long unsigned int a
cdef long long unsigned int c
cdef short signed int e

# Pointer qualifiers print as `const restrict`.
cdef int * restrict const p
cdef char * restrict buf

# Function trailers print the exception specification before `nogil`.
cdef void f() nogil noexcept:
    pass

# Integer suffixes print in upper case, `U` first.
x = 10ul
y = 10lu
z = 0xffull


# `<>` prints as `!=`.
if x <> y:
    pass
