Imports System
Imports System.Globalization
Imports RiceMath.Extreme

Namespace VbExample
    Module Program
        Sub Main()
            Dim inv As CultureInfo = CultureInfo.InvariantCulture
            Dim level As Double = Extreme.GevReturnLevel(100.0, 10.0, 2.0, 0.1)
            Console.WriteLine("return level: " & level.ToString("F6", inv))
            Dim chance As Double = Extreme.GevSf(level, 10.0, 2.0, 0.1)
            Console.WriteLine("exceedance probability: " & chance.ToString("F6", inv))

            Dim measured As UncertainResult = Extreme.GevReturnLevel(Measured.Exact(100), New Measured(10, 0.5), New Measured(2, 0.2), New Measured(0.1, 0.05))
            Console.WriteLine("uncertain return level: " & measured.ToString())

            Try
                Extreme.GevCdf(1.0, 0.0, -1.0, 0.1)
            Catch ex As ExtremeException
                Console.WriteLine("kind: " & ex.Kind.ToString())
                Console.WriteLine("field: " & ex.Field)
            End Try
        End Sub
    End Module
End Namespace
