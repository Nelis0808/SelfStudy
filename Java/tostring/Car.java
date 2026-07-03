public class Car {
    String model;
    String color;
    int year;

    public Car(String model, String color, int year) {
        this.model = model;
        this.color = color;
        this.year = year;
    }

    // Before: Car@1a43s
    // Nu: Car{model='Tesla Model S', color='Red', year=2020}
    @Override
    public String toString() {
        return "Car{" +
                "model='" + model + '\'' +
                ", color='" + color + '\'' +
                ", year=" + year +
                '}';
    }
}
