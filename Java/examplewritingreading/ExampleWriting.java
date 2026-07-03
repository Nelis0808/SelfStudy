package examplewritingreading;

import java.io.FileNotFoundException;
import java.io.FileWriter;
import java.io.IOException;

public class ExampleWriting {
    // FileWriter = good for small/mid size
    // BufferedWriter = good for big size
    // PrintWriter = best for structured data, report/logs
    // FileOutputStream = binary files (img's, audio)
    String filepath = ".\\examplewriting\\example.txt";
    // Will write on each line, no need for \n
    String textContent = """
            Hello World!
            This is a text file created using FileWriter in Java.
            It demonstrates how to write text to a file and handle exceptions.
            """;

    public ExampleWriting() {
        try (FileWriter writer = new FileWriter(filepath)) {
            writer.write(textContent);
            System.out.println("File has been written");
        } 
        catch (FileNotFoundException e) {
            System.out.println("Could not locate file location");
        }
        catch (IOException e) {
            System.out.println("Could not write file!");
        }
    }
}
