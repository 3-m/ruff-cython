# parse_options: {"mode": "cython"}
cdef cppclass RegularPolygon(Shape):
    float radius
    int n
    __init__(int n, float radius):
        this.n = n
        this.radius = radius
    __dealloc__():
        pass
    float area() noexcept const:
        return this.radius
    void do_with() except *:
        with open("anything") as handle:
            return
cdef cppclass WithStatic:
    @staticmethod
    double square(double x):
        return x * x
cdef cppclass WithTemplate[T]:
    T value
    void set_value(T value):
        this.value = value
