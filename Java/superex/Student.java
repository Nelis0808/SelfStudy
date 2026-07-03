package superex;

public class Student extends Person {
    float gpa;

    public Student(String first, String last, float gpa){
        // Need constructor call, so no:
        // this.first = first;
        // this.last = last;
        super(first, last);
        this.gpa = gpa;
    }
}
