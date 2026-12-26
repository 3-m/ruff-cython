# Simple declarations with and without an initializer.
cdef int x
cdef int y = 1
cpdef double ratio = 1.0 / 3.0

# Several declarators share one base type.
cdef int a, b, c
cdef int first = 1, second = 2

# Visibility and binding modifiers precede the type.
cdef public int published
cdef readonly double measured
cdef public api int exported
cdef extern int imported
cdef inline int inlined

# The pointer star binds to the declarator, not to the type.
cdef int* attached
cdef int *detached
cdef int * spaced

# `**` is a single token meaning two pointers; a `*` applied to a pointer base
# that was written separately must stay separated.
cdef char **argv
cdef char * *separated
cdef char * **three
cdef char ** *also_three

# Arrays, including multiple dimensions and an unsized leading dimension.
cdef int row[10]
cdef int grid[3][4]
cdef int unsized[]

# A C array type may also be written in prefix position.
cdef int[10] prefix_row
cdef int[3][4] prefix_grid

cdef object obj
cdef list items = []
