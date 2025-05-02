# Meron_Gedrago_Individual_4


## Structure for this project 

```
.
├── Cargo.lock
├── Cargo.toml
├── Makefile
├── README.md
├── src
├── target
└── visuals

```

## Purpose of the project 


## [Link to Youtube video]()


### Setup on zola 

1. I followed the instructions [here](https://www.getzola.org/documentation/getting-started/installation/) on how to install zola locally and then ran 'zola init --force' to create an initial structure in the gitlab repository
2. I followed the instructructions in the theme I had chosen [here](https://www.getzola.org/themes/project-portfolio/) that walked me through the steps of how to integrate it to my repository and modify it for my case.  

### Deploy on AWS 

After adapting the selected zola theme, I deployed it on AWS by creating a bucket on S3 where the static website can be hosted and an IAM user to allow the website to be updated when a new update is pushed into the gitlab respository. As pictured below, we can see the bucket on AWS and the link to the static website 

<!-- ![Screenshot of a project page example](visuals/AWS_bucket.png)

![Screenshot of a project page example](visuals/Inside_bucket.png) -->

## Static website 

### Front page 

![Screenshot of a project page example](visuals/Front_page.png)

### Projects page

![Screenshot of a project page example](visuals/projects_lists.png)

#### After clicking on 'Read more' on one of the projects 

![Screenshot of a project page example](visuals/Proj_full_description.png)

#### After clicking on 'Hackathon' as type of projects  

![Screenshot of a project page example](visuals/Hackathon_page.png)

### Skill and Technology page 

![Screenshot of a project page example](visuals/skills_and_tech.png)


