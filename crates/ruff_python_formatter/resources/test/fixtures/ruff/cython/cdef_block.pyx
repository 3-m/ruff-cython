cdef:
    int width
    int height

cdef public:
    int published
    double also_published

cdef readonly:
    int measured

cdef extern:
    int imported
