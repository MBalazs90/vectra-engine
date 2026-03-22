// Plain strings — not gql tagged templates — to avoid SSR bundling issues
// with graphql-request's gql tag calling .replace() on undefined.

export const POSTS_QUERY = `
  query Posts(
    $status: PostStatus
    $categorySlug: String
    $tagSlug: String
    $search: String
    $sortField: PostSortField
    $sortDirection: SortDirection
    $limit: Int
    $offset: Int
  ) {
    posts(
      status: $status
      categorySlug: $categorySlug
      tagSlug: $tagSlug
      search: $search
      sortField: $sortField
      sortDirection: $sortDirection
      limit: $limit
      offset: $offset
    ) {
      nodes {
        id
        title
        slug
        excerpt
        status
        contentHtml
        author {
          displayName
        }
        category {
          name
          slug
        }
        tags {
          name
          slug
        }
        publishedAt
        createdAt
        updatedAt
      }
      totalCount
      hasNextPage
    }
  }
`;

export const POST_BY_SLUG_QUERY = `
  query Post($slug: String!) {
    post(slug: $slug) {
      id
      title
      slug
      contentMarkdown
      contentHtml
      excerpt
      status
      author {
        displayName
        username
      }
      category {
        name
        slug
      }
      tags {
        name
        slug
      }
      publishedAt
      createdAt
      updatedAt
      seoTitle
      metaDescription
      jsonLd
      ogImageAlt
    }
  }
`;

export const CATEGORIES_QUERY = `
  query Categories {
    categories {
      id
      name
      slug
      description
    }
  }
`;

export const TAGS_QUERY = `
  query Tags {
    tags {
      id
      name
      slug
    }
  }
`;

export const ADMIN_DASHBOARD_QUERY = `
  query AdminDashboard($trafficDays: Int) {
    adminDashboard(trafficDays: $trafficDays) {
      counts {
        totalPosts
        publishedPosts
        scheduledPosts
        draftPosts
        categories
        tags
      }
      recentDrafts {
        id
        title
        slug
        excerpt
        createdAt
        updatedAt
      }
      recentScheduled {
        id
        title
        slug
        excerpt
        publishedAt
        updatedAt
      }
      recentPublished {
        id
        title
        slug
        excerpt
        publishedAt
        updatedAt
      }
      traffic {
        totalViews
        uniqueVisitors
        avgReadTime
        topPagePath
        topPageViews
      }
      health {
        semanticSearchEnabled
        aiMetadataEnabled
        indexedPosts
        backendVersion
        deploymentVersion
        environment
      }
    }
  }
`;

export const POST_REVISIONS_QUERY = `
  query PostRevisions($postId: String!, $limit: Int) {
    postRevisions(postId: $postId, limit: $limit) {
      id
      postId
      title
      slug
      contentMarkdown
      excerpt
      categoryId
      tagIds
      seoChecklist {
        intentCovered
        originalInsight
        firsthandExperience
        evidenceAndSources
        clearTitleAndDescription
        internalLinksAdded
        notes
      }
      sourceStatus
      kind
      createdAt
    }
  }
`;

export const CREATE_POST_MUTATION = `
  mutation CreatePost($input: CreatePostInput!) {
    createPost(input: $input) {
      id
      slug
    }
  }
`;

export const UPDATE_POST_MUTATION = `
  mutation UpdatePost($id: String!, $input: UpdatePostInput!) {
    updatePost(id: $id, input: $input) {
      id
      slug
    }
  }
`;

export const DELETE_POST_MUTATION = `
  mutation DeletePost($id: String!) {
    deletePost(id: $id)
  }
`;

export const DUPLICATE_POST_MUTATION = `
  mutation DuplicatePost($id: String!) {
    duplicatePost(id: $id) {
      id
      slug
    }
  }
`;

export const PUBLISH_POST_MUTATION = `
  mutation PublishPost($id: String!) {
    publishPost(id: $id) {
      id
      status
    }
  }
`;

export const SCHEDULE_POST_MUTATION = `
  mutation SchedulePost($id: String!, $publishAt: String!) {
    schedulePost(id: $id, publishAt: $publishAt) {
      id
      status
      publishedAt
    }
  }
`;

export const SAVE_POST_REVISION_MUTATION = `
  mutation SavePostRevision($id: String!, $input: UpdatePostInput!, $kind: PostRevisionKind) {
    savePostRevision(id: $id, input: $input, kind: $kind) {
      id
      kind
      createdAt
    }
  }
`;

export const RESTORE_POST_REVISION_MUTATION = `
  mutation RestorePostRevision($postId: String!, $revisionId: String!) {
    restorePostRevision(postId: $postId, revisionId: $revisionId) {
      id
      status
      updatedAt
    }
  }
`;

export const UNPUBLISH_POST_MUTATION = `
  mutation UnpublishPost($id: String!) {
    unpublishPost(id: $id) {
      id
      status
    }
  }
`;

export const BULK_PUBLISH_POSTS_MUTATION = `
  mutation BulkPublishPosts($ids: [String!]!) {
    bulkPublishPosts(ids: $ids) {
      affectedCount
    }
  }
`;

export const BULK_UNPUBLISH_POSTS_MUTATION = `
  mutation BulkUnpublishPosts($ids: [String!]!) {
    bulkUnpublishPosts(ids: $ids) {
      affectedCount
    }
  }
`;

export const BULK_DELETE_POSTS_MUTATION = `
  mutation BulkDeletePosts($ids: [String!]!) {
    bulkDeletePosts(ids: $ids) {
      affectedCount
    }
  }
`;

export const CREATE_CATEGORY_MUTATION = `
  mutation CreateCategory($input: CreateCategoryInput!) {
    createCategory(input: $input) {
      id
      name
      slug
    }
  }
`;

export const CREATE_TAG_MUTATION = `
  mutation CreateTag($input: CreateTagInput!) {
    createTag(input: $input) {
      id
      name
      slug
    }
  }
`;
