Plan: add the scoped CPAN Actions workflow and update Perl install guidance.
First I will inspect repository gate and existing Perl package/test conventions.
Then I will write the workflow, docs, and repository-only workflow assertions.
I will run focused Perl checks and the declared project gate without network use.
Implemented the workflow, CPAN install section, README entry, and repository-only workflow assertions.
Adjusted the duplicate check so an existing MetaCPAN release exits before the upload command.
Next I will run the Perl distribution/docs tests and Perl formatting/lint checks; then the project gate.
